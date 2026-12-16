# How a StratoLogger CF forms its header apogee, and what lifts it

Macie XL flight 1's StratoLogger CF log states an apogee of 2,765 ft (842.8 m) in its header, 14 to 17 m above the
apex its smooth trace gives by earlier fits, while the real-flights report carries a 1.23 m logger term (#1937).
This note asks how PerfectFlite forms the `Apogee:` line of a `.pf2` header, how often and how far a disturbance
near apogee lifts it in public logs, and whether a published rule recovers the apex from the samples. Sources:
PerfectFlite's manuals, contest and record rules, and 86 public `.pf2` flights cached by earlier notes, re-read sample
by sample; it builds on [macie-xl-as-flown](macie-xl-as-flown.md) §4 and [ejection-dip-cause](ejection-dip-cause.md).
Read 2026-12-10; no GPL code opened. **Inference** marks the note's own reasoning.

**In short.**

- **PerfectFlite doesn't publish the rule.** The CF finds apogee from "instantaneous and smoothed velocity" at 20
  samples a second [P1] pp. 2, 47; no document gives a window, filter or gate for the stored value. One older manual
  warns that a sharp pressure spike can leave the apogee reading "incorrect" while the data stay right.
- **The logs show it.** The header is the highest mean of 8 consecutive logged samples (0.4 s), cut down to the
  whole foot: 74 of 86 headers exactly (95% interval 76% to 93%), 79 within 1 ft. With its one 3,454 ft spike
  replaced by the median of it and its neighbors, it gives Macie XL flight 1's 2,765 ft exactly. Six disturbed
  StratoLogger headers still miss by 3 to 156 ft. The rule is reverse-engineered, not published.
- **It keeps updating after the charge, so the lift is upward.** 35 of 42 StratoLogger headers were set after a
  charge or an ejection (68% to 94%). Header minus the apex fitted before the first disturbed sample, 41 flights:
  median +3.9 m (+0.32%); ≥ 2 m on 26 (46% to 78%), ≥ 10 m on 7 (7% to 33%), at most +40.1 m (+2.33%).
- **A fit recovers the apex.** A quadratic fitted to the 2 s before the first disturbed sample erred −0.2 m (bias),
  0.8 m (SD) on clean flights cut 0.25 s before the peak; median −0.8 m, SD 1.9 m cut 0.9 s before. Macie XL
  flight 1 fits at 822.2 to 826.6 m, 16.2 to 20.5 m under the header; its Grissom logger gives 829.0 m. The only
  published reading rule found, Tripoli's, takes "the peak altitude before ejection" [R4].

## 1. What PerfectFlite publishes

| Unit (manual) | Rate | What the docs say about apogee |
|---|---|---|
| StratoLogger CF [P1], SL100 [P2] | 20/s | "smoothed velocity" decides, "typically within +/- 0.2 seconds" (p. 2) |
| Alt15K, miniAlt/WD, HA45K [P5–P7] | 0.05–0.5 s | peak stored when "the derived rate of ascent decreases to zero" |
| Pnut [P9] | 20/s | reports the peak altitude; nothing on how it is formed |

- **Silent on the header.** The CF beeps "the peak altitude in feet" [P1] p. 20; no document says the header's
  `Apogee` is that number, who writes it (the altimeter or DataCap), or its smoother. DataCap graphs a "Smoothed
  Altitude" without saying how [P3] p. 4. No StratoLogger firmware notes are posted (only the miniAlt/WD's [P11]).
- **MachLock, the only gate described**, waits for "the speed to fall below a predetermined threshold for a period
  of time" [P1] p. 38; neither number is published ([altimeter-deploy-logic](altimeter-deploy-logic.md)). It gates
  detection, not the stored value.
- **The Alt15K's warning.** To reject "pressure transients at ejection" and Mach, it "requires a smooth, slow
  variation in pressure at apogee"; after a sharp spike in a vacuum-jar test "the data will be recorded properly for
  download but the apogee reading will be incorrect" [P5] printed p. 9. No sign or size is given.
- **Bay pressure.** Bulkheads need "a good airtight seal so that ejection gas pressure doesn't get into" the bay
  [P1] pp. 7–8; the effect on the reading isn't sized. **Inference:** gas leaking in dips the trace
  ([ejection-dip-cause](ejection-dip-cause.md)); a lift needs bay pressure below the outside air, unsized anywhere.

## 2. The rule the logs show

**The data.** The project's caches hold 131 `.pf2` files, 98 distinct by checksum. One has no header, 8 read
`PWRLOSS` (power lost in flight), one flight appears under two names, and two Stanford logs hold impossible
samples. That leaves 86 flights: 42 Pnut (firmware 1.0), 34 StratoLogger CF (1.0), 10 SL100 (1 on 1.0, 9 on 1.1).
All are public; the notes that cached them list their sources and licenses ([L2]). Exact matches to the foot:

| Rule | Pnut (42) | CF (34) | SL100 1.1 (9) | SL100 1.0 (1) |
|---|---|---|---|---|
| Highest 8-sample mean, cut down to the foot | **41** | **28** | **4** | **1** |
| … within ±1 ft | 42 | 29 | 7 | 1 |
| Highest 7-sample mean, cut down | 41 | 16 | 1 | 1 |
| Highest 9-sample mean, cut down | 36 | 18 | 1 | 0 |
| Highest raw sample | 2 | 0 | 0 | 0 |

A rounded 8-sample mean, a running median of 8, or the altitude where the Velocity column reaches 0 match at most
26 Pnut and 16 CF headers. The Pnut's low headers (58 to 1,793 ft) can't tell 7 from 8 samples; on the 44
StratoLoggers 8 samples match 33 (59% to 87%), and no other length more than 19.

- **A one-sample spike is set aside.** Replacing a sample more than a threshold (any of 50 to 700 ft) off both
  neighbors by the median of the three gives Macie XL flight 1's 2,765 ft (the 8-sample mean over 12.70 to 13.05 s
  is 2,765.6 ft) and breaks no other match: 34 of 44. Without it the plain maximum is 2,854 ft.
- **The misses.** Plain 8-sample maximum minus header: Phoenix [L1] +156 ft, Macie XL 1 +89, `masa-umich` LMFlight9
  +21, UND-ARC's flight of 2023-04-02 +15 and +16 (both units), a Harvey Mudd G69 flight +13, one more +3; each
  header still sits above the highest mean before the disturbance. No fixed stop, rejection threshold or median
  prefilter explains all six: psas Launch-14 needs tracking at least 2.5 s past its drogue, while Phoenix needs its
  windows 0.10 to 0.45 s after its drogue left out. **Inference:** the firmware handles disturbed samples in a way
  the logs don't show.
- **The Velocity column looks ahead:** the least-squares slope through 10 samples, 5 before to 4 after the row
  (bias 0.0, RMS 1.1 ft/s on 2,098 StratoLogger coast rows). **Inference:** worked out after the flight, so it says
  nothing of the header's smoothing; [the format page](../format/pf2.md) credits the altimeter but gives no method.

## 3. How often, and how far, a disturbance lifts the header

**Method.** The first disturbed sample is the first to leave a quadratic fitted to the 2 s before it by more than
8 ft or 5 robust standard deviations, whichever is larger. The smooth apex is the vertex of a quadratic fitted to
the 2 s before that sample (1 to 3 s windows give its range); the lift is the header minus it. Two Procyon logs with
a 6 s plateau at the top are left out (**Inference:** chamber tests); the
[Eggfinder flight](forum-eggfinder-gpx-vs-baro.md) gets no size (its trace swings for seconds).

- **When the header was set (42 flights).** After the logger's own charge: 28. After a second unit's charge: 4.
  After the motor's ejection (**Inference**): 1, Macie XL 1. After an event 1.6 to 2.2 s past the first charge,
  source unknown: 2. Before any charge: 6 (5 before any disturbed sample). By a lone spike, no charge: 1 (+0.6 m).

| Group | n | Median lift | Range | ≥ 2 m | ≥ 5 m | ≥ 10 m |
|---|---|---|---|---|---|---|
| All | 41 | +3.9 m (+0.32%) | −3.1 to +40.1 m | 26 (46–78%) | 13 (18–49%) | 7 (7–33%) |
| After a charge or ejection | 35 | +4.3 m (+0.39%) | −0.5 to +40.1 m | 26 (56–88%) | 13 (21–56%) | 7 (8–37%) |
| Own charge | 28 | +3.9 m | −0.5 to +40.0 m | 19 (47–85%) | | |
| Own charge, without one course's 11 flights | 17 | +4.3 m | | 12 (44–90%) | | |
| Second unit's charge | 4 | | +3.0, +4.6, +10.8, +40.1 m | 4 | | |
| Set before any disturbance | 5 | −0.2 m | −3.1 to +0.1 m | 0 | | |

Percent ranges are exact Clopper–Pearson 95% intervals; the interquartile range of the 35 is +2.0 to +6.6 m. The
−3.1 m flight (an ISS booster log, [L2]) set its header 0.25 s before its first disturbed sample, and its fit
windows spread 3.5 m: fit scatter, not a pull-down.

- **The largest lifts.** UND-ARC's full-scale flight of 2023-04-02 [L3], +40.0 and +40.1 m (+2.33%) on its two units
  (one bay, **Inference**): after the primary's charge its samples dip 349 ft, then overshoot by up to 283 ft. Then
  Macie XL 1 (+16 to +21 m), psas Launch-14 [L4] (+13.0 m), UND-ARC's 2023 NSLI flight (+10.6 and +10.8 m).
- **The sign.** Of 38 disturbed flights, against the ascent extrapolated over the next 1.5 s, 31 dip and rise (29
  dip first), 5 only rise, 2 only dip. **Inference:** a dip lowers the 8-sample mean only after the maximum is set,
  so it never lowers a header; the rise that follows lifts it.
- **Motor ejection (Inference).** Among the StratoLoggers only Macie XL 1 looks like the motor: its disturbance
  starts 3.1 s before the altimeter's own drogue, still climbing about 30 ft/s by fits. On 4 Pnut flights an
  ejection-like disturbance set the header; the 3 with a usable fit sit 1.3 to 3.1 m above it (no charge times).
- **A second unit in the same bay shows nothing.** In five pairs both headers rose alike; each pair's header
  difference matches its fitted-apex difference within 3.2 ft (1.0 m). Only a fit, or a logger the disturbance
  misses, exposes the lift. What sets its size (vent area, bay volume, charge size) isn't in the logs.

## 4. Which number counts, and recovering the apex

- **Contest and record rules.** Tripoli's records page reads the data: "If ejection occurs, the peak altitude
  before ejection is the official altitude" [R4]. IREC [R1] §2.5 and the American Rocketry Challenge [R5] 4.6 score
  what the altimeter beeps or displays, with no spike or disturbance rule; Student Launch [R3] 6.1.4 doesn't say how
  its scoring altimeter is read; NAR's code [R6] wasn't reached. **Inference:** Tripoli's rule reads low by about
  g·Δt²/2 for a charge Δt early; Macie XL 1's last clean sample (2,695 ft, 12.35 s) is 9 to 17 ft under the fits.
- **A fit rule.** Find the first disturbed sample as in §3, or take the drogue time if it comes first; fit a
  quadratic to the 2 s of samples before it; the apex is its vertex. Tested on 41 flights whose header was set
  before any disturbance (37 Pnut, 4 StratoLogger), cut at a chosen time before the peak; error is rule minus
  header, the header taken as its foot plus 0.5 ft:

| Cut before the peak | Bias | SD | 5th to 95th percentile |
|---|---|---|---|
| 0 s | −0.1 ft (−0.02 m) | 1.0 ft (0.3 m) | −1.7 to +2.3 ft |
| 0.25 s (a StratoLogger's usual early firing) | −0.5 ft (−0.2 m) | 2.7 ft (0.8 m) | −4.1 to +2.6 ft |
| 0.5 s | −1.3 ft (−0.4 m) | 3.4 ft (1.0 m) | −4.2 to +0.7 ft |
| 0.9 s (as on Macie XL 1) | −2.7 ft (−0.8 m), median | 6.3 ft (1.9 m) | −8.0 to +10.3 ft |

- **A simpler rule reads low.** The highest 8-sample mean before the first disturbed sample sits a median 1.0 m
  (interquartile 0.8 to 1.2 m) under the fitted apex on 26 own-charge flights: the charge fires before the peak.
- **Macie XL flight 1.** Its dip starts at 12.40 s (2,690 ft), but 6 ft is under the §3 threshold, which flags
  12.45 s. Cut at 12.40 s, 1 to 3 s windows give 824.3 to 826.6 m (2 s: 825.9 m); cut at 12.45 s, 822.2 to 825.6 m (2 s:
  824.5 m). The header is 16.2 to 20.5 m (2.0% to 2.5%) above. The Grissom, cut before its own first disturbed
  sample, gives 829.0 m (829.0 to 831.1 m), 3.1 m (0.4%) above the 12.40 s fit, inside the pair spread of
  [dual-altimeter-spread](dual-altimeter-spread.md).
- **Macie XL flight 2** (drogue 14.25 s, first disturbed sample 14.30 s): 973.0 to 973.3 m, 4.5 to 4.8 m (0.46% to
  0.50%) under the 977.8 m header. Its EasyTimer log reads height 0 on every row: no second barometric reference.
- **What the rule leaves:** ±1 m (SD) for a cut within 0.5 s of the peak, ±2 m with a −0.8 m lean at 0.9 s. It
  removes the lift, not the warm-air error or the unit's calibration.
- **What it would move (Inference).** Against the report's predictions then (706.2 m and 692.6 m), flight 1's error
  goes from −16.20% to −14.1% to −14.6%, flight 2's from −29.16% to about −28.8%. Both moves flatter HPR Sim,
  which is why issue #1937 asks for a decision before the reading rule changes.

## What this suggests

- **For #1937, the logger term has a known shape.** A PerfectFlite header is the maximum of a 0.4 s mean that keeps
  running after the charges, so its error is one-sided and upward: median +3.9 m, up to +40 m in public logs.
  The 1.23 m term covers precision, not this. Either carry a lift term measured from the flight's own trace (16.2
  to 20.5 m for flight 1, 4.5 to 4.8 m for flight 2), or read the apex by the §4 fit and quote its ±0.8 to ±1.9 m.
- **A test can pin it.** The rule with the spike set aside reproduces flight 1's 2,765 ft from the committed log:
  a test can hold the reader to its window (12.70 to 13.05 s), the dip's start (12.40 s) and the lift.
- **Reported apogees elsewhere carry it too (Inference).** IREC scores come from such readouts; where a
  StratoLogger scored, the reading can sit a few meters high. That works against the simulated-high bias of
  [apogee-bias](apogee-bias.md) and [sl-true-height](sl-true-height.md): reading the apex would widen it slightly.

## Open questions

- Why six disturbed headers miss the 8-sample rule by 3 to 156 ft, and whether the altimeter or DataCap writes the
  header: unpublished. What sizes the lift: the logs don't record vent area, bay volume or charge size.
- Only 4 StratoLogger flights qualify for the clean-flight test; it rests on Pnut logs (37 of 41).
- Not reached (plain fetches refused): NAR's code rule 14.10 and "Altitude Data" page, the rules documents
  Tripoli's records page links, and Rocketry Forum thread 22040 ("TARC Altimeter Anomalies"). Does any exclude a
  disturbance before the charge, not only the charge's spike?

## Sources

All read 2026-12-10. PerfectFlite documents (© PerfectFlite, no license stated; cited only) are at
`http://www.perfectflite.com/Downloads/` under the file name given; pages are printed pages unless noted.

- [P1] *StratoLoggerCF Users Manual*, 50 pp.: `StratoLoggerCF%20manual.pdf`
- [P2] *StratoLogger (SL100) manual*: `StratoLogger%20manual.pdf`
- [P3] *DT4U Users Manual*, 9 pp. (2014): `DT4U%20manual.pdf`
- [P5] *Alt15K manual*, 14 pp. (2003; printed p. 9 is PDF p. 12): `Alt15K%20manual.pdf`
- [P6] *miniAlt/WD manual*: `miniAltWD%20manual.pdf`; [P7] *HA45K manual*: `HA45K%20manual.pdf`
- [P9] *Pnut manual*: `Pnut%20manual.pdf`; [P11] *miniAlt/WD Firmware Revision History*: `MAWD%20FW%20revs.pdf`
- [R1] ESRA, *IREC 2026 Rules & Requirements* v1.0, §2.5, pp. 13–14 (CC BY 4.0).
  <https://www.esrarocket.org/s/IREC-Rules-and-Requirements-Document-2026-v10-f8wf.pdf>
- [R3] NASA, *2027 Student Launch Handbook*, 6.1.4 (p. 10) and 2.6.8.3.
  <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>
- [R4] Tripoli Rocketry Association, *Records* page. <https://www.tripoli.org/records>
- [R5] AIA and NAR, *2027 American Rocketry Challenge Rules*, 4.6 (all rights reserved; cited only).
  <https://www.rocketrychallenge.org/wp-content/uploads/2027-American-Rocketry-Challenge-Rules-.pdf>
- [R6] NAR, *U.S. Model Rocket Sporting Code* (2024-08-10), not reached.
  <https://www.nar.org/wp-content/uploads/2024/04/USMRSC%E2%80%94August-10-2024.pdf>
- [L1] rlhatcher, *rocketry-files* (MIT): Macie XL flights 1 and 2 (with the Grissom log), and `phoenix/`.
  <https://github.com/rlhatcher/rocketry-files/tree/2ddcaf8858a71f9b4d910877c603ed95fe0a9769/macie>
- [L2] The other logs; their sources and licenses: [ejection-dip-cause](ejection-dip-cause.md),
  [apogee-fire-latency](apogee-fire-latency-in-logs.md), [delay-offset](delay-offset-in-flight-logs.md),
  [repeat-flight](repeat-flight-apogee-spread.md), [evidence-gaps](public-logs-evidence-gaps.md).
- [L3] UND-ARC, *RocketModels-2023* (MIT). <https://github.com/UND-ARC/RocketModels-2023>
- [L4] Portland State Aerospace Society, *Launch-14* (no license; cited only). <https://github.com/psas/Launch-14>
