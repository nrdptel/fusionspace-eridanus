# How long a u-blox fix's error stays correlated, at rest and moving

This note sizes how slowly a hobby tracker's position error changes, and so how much averaging fixes helps. It
serves [M2.13a](../ROADMAP.md): its width line ([ADR-347][adr-347] decision 1) bounds each level's 90th percentile
half-width by a figure fixed beforehand from the level's noise, and its synthetic tracks need realistic noise. It
builds on [tracker-fix-noise-and-gaps](tracker-fix-noise-and-gaps.md) §3. Trust: no published static test of a u-blox
M8, M9 or M10 gives an autocorrelation; the figures come from a u-blox in a car, seven u-blox receivers' 12 h means,
an SBAS study and 14 resting segments of 11 public tracks fitted here, each **measured** (with source) or **Inference**.

**In short.** A u-blox fix's error is far from white at every scale measured. Early and Sykulski's fit (1/e at
100 s, then a 760 s tail; a receiver with σ about 10 m) [E1] sits in the middle of what was found. A u-blox 6T in a
car decorrelates to 1/e in about 15 to 24 s, read from 200 s windows that can't see anything slower [L3]. Seven
u-blox receivers logged 12 h on one antenna ended with means off the truth by an RMS of 0.21 m per axis, about twice
what the fit leaves after 12 h (§1, from [L4]). SBAS lowers the error but leaves it first-order from 25 s to 23 min
[L5]; no source compares one receiver with SBAS on and off. In the public tracks, 6 pad segments of 923 to 4,055 s
fall to 1/e at 47 to 123 s, against an expected 61 to 80 s for the fit seen through the same estimator; five fit
56 to 178 s, a sixth poorly. The 4 landed segments (at most 131 filled seconds) can't tell these apart. So the mean
of ten minutes of 1 Hz fixes keeps 0.41 to 0.65 of one fix's σ under the five fits, 0.58 under [E1], and about 0.36
to 0.53 by the tracks' Allan deviation: a gain of 1.5 to 2.8 times, like 2 to 8 independent fixes, not the 24.5
times white noise would give (§5). No u-blox track holds its fix at rest (§4).

## 1. What published tests measure

| Source | Receiver and setup | Measure | Value |
|---|---|---|---|
| [E1] pp. 11–12 | Not named; static, 12 h | ρ(τ) fit | exp(max(−τ/100 s, −τ/760 s − 1.35)) |
| [L3] Fig. 2, p. 3 | u-blox 6T, car, 5 Hz, three 200 s sequences | Autocorrelation | 0.5 at 10–19 s, 1/e at 15–24 s |
| [L4] Tables 3–4, p. 39 | 7 u-blox M8, M9, F9; one antenna; 12 h; no SBAS | Mean − truth | −0.42 to +0.38 m per axis |
| [L5] pp. 10–11 | SBAS avionics receivers, 24 h × 6 days | Spectrum | first-order, 25 s to 23 min |
| [L7] printed p. 47 | Broadcast orbits against precise ones | Autocorrelation | 0.98 at 50 s; 0.21–0.23 at 30 min |
| [L8] Table II, p. 4 | Phones walking, 1 Hz (not u-blox) | AR(3) fits | 1/e at 5 to 41 s |
| [L9] Table II, pp. 13–14 | Phones on a campus, RTK truth (not u-blox) | AR(2), offset removed | 1/e at 29 to 69 s |

- **No static u-blox fit** (measured absence). [L2] fits two low-cost receivers' standalone errors with white noise
  plus first-order Gauss–Markov terms; [L1] splits GNSS position errors by Allan variance into Gauss–Markov, white,
  random-walk and flicker terms. Both are paywalled, and their abstracts give no times.
- **The car** [L3] (measured): a u-blox 6T with a patch antenna, truth from an inertial reference at 100 Hz, urban
  roads at about 30 km/h. Read from Fig. 2 by pixels, two of each axis's three curves cross zero by 30 to 50 s, the
  third near 90 s. In one 520 s run the error climbs about 6 m over 5 min and returns (Fig. 1). That the curves are
  the 6T's (named on p. 8) is **Inference** from the matching 5 Hz.
- **Read through a short window** (**Inference**). A 200 s window loses what lives for minutes: on Early and
  Sykulski's ρ, §3's estimator reads a median 16.5 s at 120 s and 33.8 s at 300 s. So the car's 15 to 24 s doesn't
  show a faster decorrelation in motion; it bounds the fast part.
- **A slow part exists** (measured [L4], then **Inference**). For a circular Gaussian σ = CEP/1.1774: 0.93 m per
  axis for the NEO-M8N's 1.09 m CEP, and Early and Sykulski's ρ keeps 0.105σ in a 12 h mean, about 0.10 m. The 14
  offsets (from Table 4's positions) have an RMS of 0.21 m, 0.16 m for the five M8 and M9; the largest, 0.42 m, is the
  ZED-F9T the author flags as odd. One antenna, sky and day make one sample: it suggests a slower part, no more.
- **Why** (measured [L7], then **Inference**). With broadcast orbits and clocks on one frequency, orbit, clock and
  air errors together move a carrier-based position 3.9 to 5.6 cm in 50 s (Table 6.1, printed p. 96): over a
  landing, an offset. Averaging removes the faster multipath and noise and leaves the offset.
- **Phones** [L8] walking, [L9] on a campus (measured; a fallback): 1/e at 5 to 69 s, after [L9] removes a constant
  offset of 1.0 to 6.4 m per axis, as large as the wander left: the slowest part is again outside the fitted time.

## 2. Does SBAS change it?

- **It shrinks the error** (measured): the NEO-6 sheet states 2.5 m CEP, 2.0 m with SBAS (the earlier note's [A1]).
- **It doesn't whiten it** (measured [L5]). Certified EGNOS receivers on surveyed sites: σ 0.32 m horizontal. A
  first-order filter fits the spectrum over periods of 25 s to 23 min, with a peak at 4 s from the fast-correction
  refresh; the six days' series correlate, repeating with the sidereal day. In Fig. 15 the spectrum still rises at
  10⁻⁴ Hz, a 2.8 h period (read from the figure). These receivers smooth with the carrier for 100 s; a tracker's don't.
- **No same-receiver comparison.** No source logs one receiver with SBAS on and off and reports its correlation time,
  and none tests u-blox static hold or the dynamic platform models. The change is **unbounded** here.
- **A lead** [L6]: an analysis on a drone flight stack's issue tracker read a navigation filter's position residuals
  in 285 public flight logs: 1/e at 3.7 s in plain 3D fix, 3.9 s with SBAS. Not receiver error, but no shortening.

## 3. What the public tracks give

**Method** (measured with scripts cached under `refs/`). The 57 public files of tracker-fix-noise-and-gaps §5, read
by its parser; no private file. A tracker moves when the mean position of the next 30 s differs from the last 30 s by
over 10 m across or 10 m in height; a silence over 600 s also ends a segment. *Pad*: rest on the rail, to 10 s
before liftoff. *Landed*: from 10 s after landing to the first movement. A segment needs 100 s and 60 filled
one-second bins. Correlation is of east and north about the segment mean, pooled; the 1/e lag is its first fall
below 1/e. Fits: ρ = exp(−τ/T) against the estimator's own expectation (mean removal and gaps included), lags to L/3.

**What the estimator does to a known ρ** (measured, Monte Carlo, 400 gap-free series per cell): the 1/e lag it
returns, against a true 100 s.

| Segment length L | 120 s | 300 s | 600 s | 1,000 s | 2,000 s | 4,000 s |
|---|---|---|---|---|---|---|
| [E1], median (5–95%) | 16.5 (8–27) | 33.8 (17–60) | 50.3 (29–90) | 59.0 (36–113) | 71.3 (49–121) | 81.2 (58–137) |
| exp(−τ/30 s), expected | 13.9 | 21.4 | 25.3 | 27.1 | 28.5 | 29.2 |
| exp(−τ/100 s), expected | 18.4 | 38.4 | 58.2 | 71.4 | 84.3 | 91.8 |

Up to 300 s the fit reads like a 100 s exponential, overlapping a 30 s one; no segment can see a 760 s tail.

**The segments** (measured). Receivers: Featherweight's tracker carries a u-blox M10 [S1] (a 2021 unit's isn't
dated); the AltOS boards, told apart by their telemetry packets [S3], carry a u-blox MAX-7Q, MAX-8Q, MAX-8C or
MAX-10S by version [S2] Table 12. The logs hold about one fix a second (Featherweight's receiver solves 10 [S1]).

| Id | Device, year | Kind | L s (filled) | σ_H m | 1/e lag s | [E1]'s lag, expected (5–95%) s | Fit T s |
|---|---|---|---|---|---|---|---|
| P02 | Featherweight station, 2026 | pad | 3,267 (1,506) | 2.02 | 72.9 | 75 (51–125) | 89 |
| P04 | Featherweight station, 2025 | pad | 2,140 (1,528) | 0.73 | 91.2 | 74 (47–132) | 447, poor |
| P19 | Featherweight station, 2025 | pad | 2,539 (1,908) | 1.42 | 123.1 | 78 (52–122) | 178 |
| P43 | TeleMega v1–4, 2017 | pad | 923 (852) | 1.52 | 49.1 | 61 (35–111) | 56 |
| P44 | TeleMega v1–4, 2017 | pad | 1,131 (972) | 1.43 | 47.5 | 65 (38–116) | 56 |
| P56 | TeleMetrum v2+, 2026 | pad | 4,055 (2,348) | 0.53 | 57.0 | 80 (57–122) | 56 |
| P53 | TeleGPS, 2025 | landed | 215 (118) | 0.69 | 10.2 | 22 (10–30) | 20 |
| P19 | Featherweight station, 2025 | landed | 969 (102) | 1.61 | 12.8 | 23 (8–36) | 22 |
| P12 | Featherweight station, 2021 | landed | 139 (131) | 1.82 | 14.6 | 21 (10–31) | 32 |
| P12 | Featherweight station, 2021 | landed | 128 (85) | 1.29 | 8.6 | 13 (7–18) | 16 |

σ_H is the per-axis scatter about the segment mean. [E1]'s lag: what Early and Sykulski's ρ is expected to read as
on that segment's length and gaps, with the Monte Carlo 5–95%. Four pad segments of 175 to 491 s are left out (fits
141 s, 501 s and twice the grid's edge). P04 sits on a 1 to 2.8 m grid with σ under 1 m; its fit misses its own lag.

- **Long pad segments match the fit's fast part** (measured). Four of the six 1/e lags fall inside the fit's 5–95%
  range; P19 sits just above it, P56 just below. Their fits give T = 56 s (all three AltOS boards), 89 and 178 s.
  Height decorrelates more slowly than position in 5 of the 6 (1/e at 54 to 222 s).
- **Landed segments can't separate the models** (measured). All four lags, 8.6 to 14.6 s, fall inside the fit's
  range on the same gaps; their fits give 16 to 32 s, also consistent. Cut to the landed lengths, the pad segments
  give median lags of 17.1 s (130 s pieces, 80) and 25.6 s (215 s, 47); P53's landed 10.2 s sits below the 215 s
  pieces' 10th percentile, 13.8 s. **Inference:** nothing measured shows a landed fix decorrelating more slowly than
  one on the pad; one decorrelates faster than 90% of pad pieces its length, the side where a pad figure errs wide.
- **Allan deviation** (measured). In the 4 segments over 2,000 s, at τ = 600 s it is 0.36 to 0.53 of σ (Early and
  Sykulski: 0.45; white noise: 0.04), nearly flat from 60 to 600 s, as a correlated error's is. σ is corrected for
  the variance a segment's mean removes under the fit (the ratios drop 5 to 8%). Each value rests on 2 to 5
  independent differences: a 90% range of 0.23 to 1.73 times at 2 degrees of freedom, 0.48 to 1.49 at 5.
  Two-exponential fits of these segments wander and don't pin a component near 760 s.

## 4. Does a u-blox hold its fix at rest?

- **AltOS** (measured): position to 10⁻⁷°, height to 1 m; 34 of 5,214 resting fixes repeat the one before, never
  three alike in a row. No static hold shows.
- **Featherweight station logs** (measured) repeat 8 to 623 times a segment, runs up to 12, but their latitude moves
  in steps of about 2.55 × 10⁻⁵° (about 2.8 m) and height in 0.1 ft, and in P04 the received-packet counter rises on
  all 623 repeated rows. **Inference:** grid repeats of fresh packets, not a held fix.
- **Not u-blox** (measured): an Eggtimer TRS stream (module not named) repeats 1,168 of 1,206 ground fixes, 191 in a
  row: held output. It is left out of every figure here, as is an Eggfinder's (SiRF) 114 s pad segment.

## 5. The factor ten minutes of 1 Hz fixes buy

The variance of a mean of N fixes is σ²/N² × Σᵢⱼ ρ(|i − j|); the table gives the share of σ it keeps for N = 600,
and the number of independent fixes that would give the same (**Inference**, computed twice from the closed sum).

| Model for ρ | Basis | σ kept | Like fixes |
|---|---|---|---|
| White noise | none measured | 0.041 | 600 |
| exp(−τ/16 s) | [L3]'s car, a lower bound on the time | 0.23 | 19 |
| exp(−τ/56 s) | three AltOS pad segments | 0.41 | 5.9 |
| exp(−τ/89 s) | P02 | 0.50 | 4.0 |
| Early and Sykulski [E1] | 12 h static fit | 0.58 | 3.0 |
| exp(−τ/178 s) | P19 | 0.65 | 2.4 |
| exp(−τ/447 s) | P04, a poor fit | 0.82 | 1.5 |
| Half 16 s, half 1,000 or 3,600 s | [L4]'s slow part, sized as a bound | 0.66–0.71 | 2.0–2.3 |

- **The tracks' floor** (**Inference** from measured values). The Allan variance at τ is the variance of a τ mean
  less its covariance with the next, so with positive correlation a 600 s mean keeps at least A(600)/σ in
  expectation: here 0.36 to 0.53, each loose (§3).
- **So:** ten minutes improve a landing point about 1.5 to 2.8 times (1.2 on P04's poor fit), 1.7 under Early and
  Sykulski, never 24.5. A shorter assumed time makes averaged fixes look more precise: for M2.13a the flattering side.

## What this suggests

- **M2.13a's width bound** (**Inference**). Fix each level's bound from its σ times the share of σ that the
  reading's averaging window keeps under a correlated ρ: 0.58 for ten minutes under Early and Sykulski, 0.66 to 0.71
  with a slow part. A bound from σ/√N would be 14 to 17 times too narrow for ten minutes of fixes.
- **M2.13a's synthetic noise** (**Inference**). Correlate each level's noise with Early and Sykulski's ρ, the only
  long static fit, which the long pad segments match. Add one level with half its variance at 1,000 s or more, the
  slow part [L4] and [L5] suggest: a reader tuned on the 100 s fit alone could pass and be too narrow on real tracks.
- **Pad fixes stand in for landed ones** (**Inference**): same receiver, and no landed segment decorrelates slower.
- **Height needs its own time:** it decorrelates more slowly than position in 5 of 6 pad segments.

## Open questions

- No fitted autocorrelation or Allan deviation of a static standalone u-blox M8, M9 or M10 fix: [L1] and [L2] are
  paywalled, and a test logging one for hours under an open sky would answer it.
- No measurement of a descending or swinging receiver's error correlation: the car [L3] and the phones [L8], [L9]
  are the only moving ones, and a descent track has no truth to measure against.
- SBAS on against off, u-blox static hold, the dynamic platform models: no correlation measurement found. A textbook
  value quoted in [L6]'s issue text (position correlation times "up to 100 seconds") was not read.
- No landed segment longer than 215 s with dense fixes; whether a tracker lying in grass differs from one on the pad.
- Which receiver each AltOS board carries (the packets narrow each to two to four), and whether it used SBAS: the
  mode byte held 1 in every fix, a value its table doesn't list [S3] Table 17.

## Sources

Read 2026-12-10; cached under `refs/research/` (gitignored), cite only unless a license is named.

- [E1] Early and Sykulski, arXiv:1904.12064v2 (2019; JTECH 2020), pp. 11–12, <https://arxiv.org/abs/1904.12064>.
- [L1] Niu X. et al., GPS Solutions 18, 231–242 (2014), doi:10.1007/s10291-013-0324-x (abstract only).
  [L2] Radi A. et al., IEEE/ION PLANS 2018, <https://ieeexplore.ieee.org/document/8373371/> (abstract only).
- [L3] Tao Z. and Bonnifait P., ENC 2015, <https://hal.science/hal-01142021/document>, pp. 3–5, 8.
- [L4] Ackermann J., u-blox receiver module evaluation, TAPR DCC 2020, pp. 37–39,
  <https://hamsci.org/sites/default/files/publications/2020_TAPR_DCC/N8UR_GPS_Evaluation_August2020.pdf>.
- [L5] Azoulai L., Neri P., Milner C., Macabiau C. and Walter T., ION GNSS 2012, pp. 9–11, Figs. 11–16,
  <https://web.stanford.edu/group/scpnt/gpslab/pubs/papers/AzoulaiWalter_IONGNSS_2012_SBAS_autoland_model_final.pdf>.
- [L6] The PX4 flight stack's GitHub issue 28837, comments of 2026-11-02.
- [L7] Olynik M., MSc thesis, University of Calgary (2002), printed pp. 31, 47, 96,
  <https://www.ucalgary.ca/engo_webdocs/MEC/02.20162.MOlynik.pdf>.
- [L8] Rostami A. et al., IEEE VTC, <https://winlab.rutgers.edu/~gruteser/papers/VTC_camera_ready.pdf>, pp. 1, 3–4.
  [L9] Kanzaki K. et al., arXiv:2609.11142v1 (2026), Appendix A, pp. 13–14, <https://arxiv.org/abs/2609.11142>.
- [S1] Featherweight, GPS tracker page, <https://www.featherweightaltimeters.com/original-gps-tracker.html>.
  [S2] Altus Metrum, *The Altus Metrum System* v1.9.22.2 (CC BY-SA 3.0), Table 12, printed p. 78. [S3] Altus
  Metrum, *AltOS Telemetry* (CC BY-SA 3.0), pp. 3–4, 6–7; both at <https://altusmetrum.org/AltOS/doc/>.
- Tracks: the public files of tracker-fix-noise-and-gaps [D1], [D3], [D5], by its labels: P02 and P04 from
  RIT-Launch-Initiative/flight-data (MIT); P12 from DOFPro; P19 from werocketry/post-flight-analysis; P43 and P44
  from AIAANortheastern/KarmanSims; P53 from parsa-novin/UGA-IREC; P56 from psas/Launch-14. Statistics only.

[adr-347]: ../decisions/0347-the-2026-11-14-review-landing-points-held-to-tracked-landings-predictions-first.md
