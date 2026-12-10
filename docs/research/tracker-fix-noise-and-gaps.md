# How noisy and how gappy a hobby tracker's fixes are, in descent and at landing

This note sizes the two flaws a landing point read from a hobby tracker's track inherits: each fix's scatter and the
fixes that never arrive. It serves [M2.13a](../ROADMAP.md), whose rule ([ADR-347][adr-347] decision 1) must state,
with a source for each, the fix noise and dropout its synthetic tracks cover, the worst sourced level among them. It
builds on [gnss-log-fields](gnss-log-fields.md) (what each log keeps) and [wind-from-descent](wind-from-descent.md),
and leaves the boost to [gnss-in-boost](gnss-in-boost.md). Trust: the makers' figures are read from their sheets; the
poor-sky levels come from other receivers than trackers carry; dropout is counted from 39 public tracks and 12 private.

**In short.** Makers state 1.5 to 2.5 m CEP (half the fixes inside) for the receivers hobby trackers carry, most for
a 24 h static test at a strong signal [A1]–[A11]. The FAA measured a 95% horizontal error of 2.03 to 3.13 m at 22
North American sites, 11.11 m at the worst [M1]. For older loggers a poor sky or a downturned antenna multiplied the
error by 2 to 6 and fattened its tail: median 17.4 m in a closed conifer forest, 6.2 to 9.6 m antenna down [M5]. Fix
error is not white: a static fix keeps a correlation of 0.55 after a minute and 0.12 after ten [M8]. Logs written on
board lose a median 3.5% of descent fixes (worst 36%), longest gap 4 s; logs received by radio lose a median 28%
(worst 56% at 1 Hz), gaps up to 30 s, and in 9 of 21 the last fix is over 50 m up, the worst 855 m (measured, §5).
The rocket drifts on after its last fix, so a landing read from it lies up-drift of the truth, nearer the pad in 9 of
11 checked tracks: under ADR-347 that makes a short prediction look less short, the flattering side (§7).

## 1. What the makers state

| Receiver (tracker, per the notes) | Stated, horizontal | Conditions stated | Source |
|---|---|---|---|
| u-blox NEO-6 (older BRB900) | 2.5 m CEP; 2.0 m with SBAS | 24 h static, −130 dBm | [A1] Table 2, p. 6 |
| u-blox NEO-M8, MAX-M8Q | 2.5 m CEP (GPS+GLONASS) | 24 h static, −130 dBm, > 6 satellites | [A2] p. 6; [A3] p. 7 |
| u-blox NEO-M9N | 2.0 m CEP | none on the accuracy row | [A4] Tables 1–2, pp. 4–5 |
| u-blox MAX-M10S (CATS Vega), SAM-M10Q | 1.5 m CEP | 24 h static, −130 dBm, > 6 satellites | [A5] p. 5; [A6] p. 5 |
| Quectel L76 | 2.5 m CEP | 24 h static, −130 dBm, > 6 satellites | [A7] p. 13 |
| SkyTraq Venus838FLPx; S1216F8-GI3 | 2.5 m CEP | none (product briefs) | [A8] p. 2; [A9] p. 1 |
| A2235-H, SiRFstarIV (Eggfinder) | under 2.5 m CEP | "Stand alone", "SA off" | [A10] Table 1 |
| OriginGPS ORG1411 (SiRFstarIV) | under 2.5 m CEP; under 5.0 m 2dRMS | static, −130 dBm | [A11] Table 9, p. 17 |

- −130 dBm on every satellite is a strong, simulator-like signal; no maker states a figure under an obstructed sky.
- u-blox's static hold, which freezes the output while slow, is off by default on the M8 ([A12] §8.4, p. 24); on the
  M10 its threshold defaults to 0, "firmware default" ([A13] Tables 18, 68), not stated. No tracker manual sets it.

## 2. Measured scatter: open sky, poor sky, antenna down

- **FAA GPS performance report #132** [M1]: October to December 2025, 1 s GPS fixes at the WAAS reference stations.
  Table 5-2 (pp. 21–22): 95% horizontal error 2.03 m (Cleveland) to 3.13 m (Barrow) at 22 sites; four low-latitude
  sites are worse: Merida 4.43, San Jose del Cabo 5.16, San Juan 8.26 and Honolulu 11.11 m. The GPS performance
  standard commits to 8 m or less as a global average, 15 m at the worst site, for an unobstructed sky [M2] pp. 56, 58.
- **MAX-M10S** [M3]: an antenna on a pole, 5 fixes averaged per stop. Survey means 0.47 to 3.17 m in the open, 0.66 to
  3.06 m under canopy, worst point 5.50 m (Tables 8–9, pp. 11–12); the canopy's effect was not significant (p. 14).
- **Forest, moving** [M4] Tables 7–8: an ATV at about 4 km/h under boreal pine and spruce, 1 s fixes against an
  aided reference. 2D RMS error 4.2 to 4.9 m for a u-blox MAX-M5Q, 6.6 to 10.2 m for a Garmin handheld.
- **Static loggers, antenna up, down and under trees** [M5] Table 2, p. 9 (SiRF III loggers that sleep between
  fixes): antenna up in the open, median 2.7 to 3.2 m; turned down 15 cm above the ground, median 6.2 to 9.6 m and RMS
  20 to 65 m; closed conifer forest, median 17.4 m and RMS 68.9 m (40.9 m without outliers). Of 5,046 fixes, 13
  (0.26%) erred by more than 300 m (p. 15). In a barn and indoors the medians were 21.0 and 18.3 m; no rocket lands
  there. Antenna position had the strongest effect in the static model, with the fix interval (p. 11).
- **Tilt** [M6]: a collar's fix success fell once tilted below 45° from horizontal and reached 0% at 30° under spruce;
  error was not measured by tilt. A rocket on its side may roll its antenna anywhere from up to down (**Inference**).

## 3. How far a landed tracker's point wanders

- **The fit** [M8] pp. 11–12: a motionless receiver logged for 12 h; per-axis σ about 10 m; a tail heavier than a
  Gaussian (Student t, scale 8.5 m, ν about 4.5); autocorrelation ρ(τ) = exp(max(−τ/100 s, −τ/760 s − 1.35)), a fast
  fall to about 155 s, then a slow one. A walker circling a square found the same shape: errors seconds apart strongly
  correlated, the correlation falling sharply by about 2.5 min and level by about 40 min [M7] pp. 11–12.
- **Wander** (**Inference** from [M8]'s fit): ρ is 0.55, 0.17, 0.12 and 0.02 at 1, 5, 10 and 30 min. Two fixes τ
  apart differ by an RMS of 2σ√(1 − ρ): 1.34σ, 1.82σ, 1.88σ and 1.98σ at 1, 5, 10 and 30 min. For a 2.5 m CEP
  receiver (σ = 2.12 m) that is 2.8, 3.9, 4.0 and 4.2 m.
- **Averaging** (same): the mean of 1 Hz fixes over 1, 5, 10 and 30 min keeps 0.91, 0.69, 0.58 and 0.43 of σ, like
  1.2, 2.1, 3.0 and 5.5 independent fixes. Ten landed minutes improve a landing point about 1.7 times, not 25.
- **In the tracks** (§5, measured): 14 public tracks with fixes after rest (11 to 984 s of them) have a 95th-percentile
  radius of 1 to 29 m, walking to the rocket included.

## 4. What the trackers log and send

- **Featherweight (LoRa, 915 MHz).** Logs 10 fixes a second up and 1 a second after apogee, valid fixes only; sends
  1 packet a second, which the station logs [B1] pp. 4, 14–16. Near the range limit packet success "should still stay
  above 50%"; after landing it is common to lose the signal to terrain (p. 11). 10 of 12 public logs end at rest (§5).
- **Altus Metrum TeleMega, TeleMetrum, TeleGPS (70 cm).** One GPS packet a second in every phase [B3] p. 6. The flash
  log is "more continuous" than the received telemetry [B2] p. 37, "not subject to radio drop-outs" [B4] p. 16. The
  signal is "often lost once the rocket is on the ground" [B2] p. 31.
- **Eggtimer (900 MHz).** The Eggfinder sends NMEA each second and records nothing on board [B5] p. 6; its LCD receiver
  loses the altitude "typically somewhere below 100' AGL" and reaches "a few hundred yards" once landed [B6] pp. 13–14.
- **Big Red Bee.** The BRB900L logs at 1 Hz from liftoff [B8] p. 3. The BeeLine sends every 5 s by default and
  repeats the last valid position when lock is lost, so its radio log can show a gap as a held fix [B10] p. 2.

## 5. Dropout in public descent tracks (measured)

**Method.** 57 public files [D1]–[D5], each fix at its own time (station rows at their receive time). A fix over
150 m up or 300 m across from its neighbors is dropped (12 were). Landing: the first fix from which 30 s stay within
15 m in height and 40 m across, or a fix near the ground after over 60 s of silence, else the last fix plus its height
over its descent rate. Share lost: one-second bins from apogee to landing with no fix, a missing tail included. Left
out: 3 tracks with kilometer height jumps (their page blames interference for two), 5 files with no flight, 1
duplicate export, 1 GPS height 330 m off its barometer, an Eggtimer TRS radio stream that is mostly landed, and the
heights of 8 Eggfinder logs ([the altitude stall](sirf-vertical-stall.md)). That leaves 39 tracks of 32 flights.

| Group | Tracks | Lost, median (worst) | Longest gap, median (worst) | Last fix up, median (worst) | Over 50 m up |
|---|---|---|---|---|---|
| On board: Featherweight, AltOS flash, Juno III's log | 18 | 3.5% (36%) | 2 s (4 s) | 14 m (365 m) | 3 |
| By radio: Featherweight station, AltOS telemetry | 21 | 28% (84%) | 5 s (30 s) | 22 m (855 m) | 9 |
| Eggfinder NMEA on a board logger, whole log | 8 | 0 to 1.4% | 1 to 7 s | heights unusable | n/a |

- **The worst cases.** 855 m: AltOS telemetry lost under a 15 m/s drogue, 56% lost, the rest point heard 36 min later
  [D5] (UGA IREC). 30 s in the air: an AltOS CSV received by radio [D5] (NUSTARS). 36% on board: a Featherweight log
  that stops 364 m up, another 106 m up [D3], cause unstated. 84% and 61%: radio files whose fixes come 5 s and 2 s
  apart at the median [D5] (ISSUIUC, PSAS Launch 14), so part of it may be the rate sent.
- **One flight, two logs.** In six flights with both, the radio log lost 1.8 to 31 percentage points more than the
  on-board log of the same flight (on board 0 to 5.3%, radio 1.8 to 34%).
- **The tail at 1 Hz.** Of 15 tracks that reach the ground, 12 put their last airborne fix 4 to 26 m up, 0.9 to 4.6 s
  from rest at 3.9 to 15 m/s: about one sample interval plus height noise (**Inference**). The other three are a
  ballistic flight, a fix at the ground and the 855 m loss.

## 6. The private collection (aggregates only)

Of the 41 flights ADR-347 counts with a track, the script reads 17 (Featherweight, AltOS, NMEA); 15 gave a descent,
in 20 tracks, 8 byte-identical to public files above. The other 12, all logged on board, lost a median 0% (worst
34%), longest gap 1 s (worst 5 s). Of the 8 with usable heights, the last fix sits a median 13.5 m up, 7 within
20 m of the ground, the worst about 620 m up. No landing point and no miss were computed.

## 7. Which way a lost last fix moves the landing point

- **The rule** (**Inference**). After the last fix the body drifts on, so a point read from it falls short along the
  drift by s ≈ v_h × h / v_d: drift speed, the last fix's height above the ground, descent rate.
- **Checked** (measured). In 11 tracks with fixes after rest and a drift over 0.8 m/s, the rest point lies down-drift
  of the last airborne fix in all 11, and farther from the pad in 9. Measured against predicted, in meters: 2.7/5,
  4.6/5, 5.0/4, 6.5/3, 8.8/4, 11.4/13, 12.4/12, 20.6/13, 28.0/27, 32.7/32, and 193/427 for the 855 m loss. A twelfth,
  the ballistic flight (112 m/s at the ground), is left out; it moved −0.1 m along its drift.
- **Its size** (**Inference**; descent rates as in [wind-from-descent](wind-from-descent.md), drifts assumed). At 1 Hz
  to the ground, 1 to 5 s of drift: 5 to 50 m at 5 to 10 m/s. Lost 100 m up at 5 m/s of drift: 80 m under a 6 m/s
  main, 20 m under a 25 m/s drogue.
- **Short and beyond** (**Inference**, ADR-347 decision 1). With the drift away from the pad, the tracked landing
  reads nearer the pad than the truth: a right prediction scores "beyond", and a short one less short or beyond. The
  bias hides the flattering side. Noise, by contrast, has no sign: it moves the read point by about σ either way.

## 8. Levels a synthetic set can cover

Per-axis σ assumes a circular Gaussian: CEP = 1.1774σ, R95 = 2.4477σ. Measured tails are heavier ([M5]'s RMS-to-median
ratios are 1.9 to 6.8, a Gaussian's 1.20); a Student t with ν about 4.5 [M8], or 0.26% of fixes past 300 m [M5], fits.

| Level | Value | Source |
|---|---|---|
| Noise, open sky, u-blox M10 | σ 1.27 m | 1.5 m CEP stated [A5], [A6] |
| Noise, open sky, other receivers named | σ 2.12 m | 2.5 m CEP stated [A1]–[A3], [A7]–[A11] |
| Noise, worst FAA site | σ 4.54 m | 11.11 m 95%, Honolulu [M1] |
| Noise, forest, moving, u-blox | σ 3.0 to 3.5 m | 2D RMS 4.2 to 4.9 m [M4] |
| Noise, antenna turned down | σ 5.3 to 8.2 m | median 6.2 to 9.6 m [M5] |
| **Noise, worst outdoors: forest, a sleeping logger** | σ 14.8 m (28.9 m: RMS less outliers) | median 17.4 m [M5] |
| Noise correlation, every level | e-folding 100 s, then 760 s | [M8] |
| Lost, on board / by radio at 1 Hz | 3.5% / 28% median; **36% / 56% worst** | §5 |
| Longest gap in the air, on board / by radio | 4 s / **30 s** worst | §5 |
| Last fix above the ground, on board / by radio | 14 m / 22 m median; 365 m / **855 m** worst | §5 |

## What this suggests

- **M2.13a's levels** (**Inference**). Noise σ of 1.3, 2.1, 4.5, 8.2 and 14.8 m, correlated by [M8]'s fit, cover each
  outdoor level's median, and a t-tail (ν 4.5) its heavier RMS. Dropout of 0, 30 and 60% at 1 Hz, gaps of 2, 10 and
  30 s, and final losses of 0 to 30, 50 to 200 and up to 900 m cover every public track.
- **"Ends in the air" needs a height.** ADR-347 refuses a track that ends in the air. The last fix of a good 1 Hz
  track sits 4 to 26 m up, so a cut near 30 m would read those and refuse the 9 radio tracks lost above 50 m.
- **The landing interval is lopsided.** Its far side, along the drift, needs s ≈ v_h × h / v_d added; widening both
  ways keeps the bias. A miss under the reading's own error (σ plus that 5 to 50 m tail) can't be told from zero:
  that is the floor for `accuracy.landing` (**Inference**).
- **Prefer the on-board log**, which lost up to 31 points less. **Landed fixes average slowly:** bound widths with
  correlated σ (ten minutes buy 1.7 times). **Held fixes are gaps:** a BeeLine repeats its last position.

## Open questions

- The 24 tracked flights whose logs the script didn't read: which formats, and do they lose more?
- No measured scatter for a SkyTraq receiver (only product briefs were found), no published autocorrelation for a
  u-blox standalone fix, no test of a patch antenna in grass; D'Eon and Delparte (2005) on tilt is behind a sign-in.
- Whether any tracker sets u-blox static hold, and why two Featherweight logs stop 106 and 364 m up.

## Sources

Read 2026-12-10; cached under `refs/research/` (gitignored). u-blox's sheets are at `content.u-blox.com`.

- [A1] u-blox, NEO-6 Data Sheet GPS.G6-HW-09005-E, Table 2, p. 6. [A2] NEO-M8 (FW3) Data Sheet UBX-15031086 R14,
  Table 1, p. 6. [A3] MAX-M8 (FW3) Data Sheet UBX-15031506 R06, Table 1, p. 7. [A4] NEO-M9N-00B Data Sheet
  UBX-19014285 R08, pp. 4–5. [A5] MAX-M10S Data Sheet UBX-20035208 R08, Table 2, p. 5. [A6] SAM-M10Q Data Sheet
  UBX-22013293 R05, Table 1, p. 5. [A12] M8 Receiver Description UBX-13003221 R28, §8.4, p. 24. [A13] M10 SPG 5.10
  Interface Description UBX-21035062 R03, Table 68, p. 163.
- [A7] Quectel, L76/L76-L Hardware Design V3.2, p. 13. [A8], [A9] SkyTraq, Venus838FLPx product brief v1 (2013)
  and S1216F8-GI3 product brief v0.3, p. 1, <http://www.skytraq.com.tw/homesite/Venus838FLPx_PB_v1.pdf>.
- [A10] Lantronix, A2235-H User Guide PMD-00029 Rev A (2019), Table 1. [A11] OriginGPS, Hornet ORG1411 Datasheet
  Rev 4.1 (2018), Table 9, p. 17, <https://download.mikroe.com/documents/datasheets/Hornet-ORG1411.pdf>.
- [M1] FAA WAAS Test Team, GPS SPS Performance Analysis Report #132 (January 2026), Table 5-2, pp. 21–22,
  <https://www.nstb.tc.faa.gov/reports/FAA_SPS_PAN_Report_132_v1.0.pdf>.
- [M2] US Department of Defense, GPS Standard Positioning Service Performance Standard, 5th ed. (2020), pp. 56, 58.
- [M3] Bene and Tomaštík, Geomatics 6, 34 (2026), doi:10.3390/geomatics6020034, pp. 5–13. [M4] Kaartinen et al.,
  Forests 6, 3218 (2015), doi:10.3390/f6093218, pp. 3227–3232.
- [M5] Forin-Wiart et al., PLOS ONE 10, e0129271 (2015), doi:10.1371/journal.pone.0129271, Table 2, p. 9; pp. 11, 15.
- [M6] Belant, Northeastern Naturalist 16(4), 577–584 (2009), Figs. 2–3. [M7] Ranacher et al., arXiv:1504.04504v2
  (2015; IJGIS 2016), pp. 9, 11. [M8] Early and Sykulski, arXiv:1904.12064v2 (2019; JTECH 2020), pp. 11–12.
- [B1] Featherweight, GPS Tracker User's Manual, 2025-02-20, pp. 4, 11, 14–16. [B2]–[B4] Altus Metrum documentation
  v1.9.22.2 (CC BY-SA 3.0), <https://altusmetrum.org/AltOS/doc/>: the main manual, printed pp. 31, 37; the
  telemetry document, printed p. 6; the TeleGPS manual, printed p. 16.
- [B5], [B6] Eggtimer Rocketry, Eggfinder User's Guide Rev B6, p. 6; Eggfinder LCD User's Guide 2.05a, pp. 13–14.
  [B8], [B10] Big Red Bee, BRB900 User Manual v0.10, printed p. 3; BeeLine GPS manual, p. 2.
- [D1] <https://github.com/RIT-Launch-Initiative/flight-data> and [D2] <https://github.com/Lmx154/RL-RocketPy-Notebook>
  (both MIT). [D3] DOFPro, <https://dofpro.org/RCK/fltdata/FlightData.html> (home page: "Creative Commons", no variant).
  [D4] The Rocketry Forum, threads 181367 and 135349. [D5] Public GitHub repositories of student teams and RocketPy,
  among them parsa-novin/UGA-IREC, NUSTARS/launch-vehicle, ISSUIUC/flight-data, psas/Launch-14,
  njitrocketry/irec26-flight-data and RocketPy-Team/RocketPy; counts only, as most carry no license.

[adr-347]: ../decisions/0347-the-2026-11-14-review-landing-points-held-to-tracked-landings-predictions-first.md
