# Macie XL as flown: the mass, motor and logger behind its two misses

HPR Sim's two largest misses among its 12 public real flights are the two flights of Macie XL, an OpenRocket design in a
public MIT repository [S1]: 706.2 m against a logged 842.8 m (−16.20%; 706.0 m since ADR-434) and 692.6 m against 977.8
m (−29.16%) ([accuracy: predicted before compared](../accuracy.md#predicted-before-compared)), with no cause claimed and
no flight mass in the repository ([public flights 2026](public-flights-2026.md) §2). This note reads the repository's
design, logs (StratoLogger `.pf2`, Grissom, EasyTimer) and the motors' certificates, and splits each miss between mass,
motor, logger and drag, for whoever explains those two rows. Masses, impulses and log readings are read from files;
every fit, sensitivity and split is this note's own 1-D model (**Inference**), within 0.4% of the stored runs. No one
weighed the rocket. Sources read 2026-12-10, the repository at commit `2ddcaf88`.

**In short: the logs say the rocket flew 10% to 24% lighter than its design file, or on much stronger motors, and the
certificates say not the motors.**
- **The stored runs fly the file's whole mass.** All nine fly 3.722 kg without a motor, about 1.565 kg of parts plus
  the stage's 2.157 kg override, which adds to them: 4.277 kg and 4.338 kg at lift-off, as HPR Sim reads to 1 g. No
  ballast part, note or weighed mass appears anywhere in the repository (§1).
- **The curves flown agree with the certificates.** The I284W curve gives 599.54 N·s, 1.28% under Tripoli's 607.3
  N·s: worth about 15 m of flight 1's 137 m. The 601I350 curve gives 600.8 N·s against 601.0, but 328.5 g of
  propellant, not 413.5 g; the certified mass lowers the prediction 4%, the wrong way (§2).
- **The logs fix impulse per kilogram, never mass.** Over the burn, flight 2's accelerometer integrates to 180.2 m/s
  against the stored run's 138.1 m/s: 30% more. At the curves' impulses the logs give a lift-off mass of 3.58–3.83 kg
  on flight 1 (−10% to −16%) and 3.31–3.57 kg on flight 2 (−18% to −24%). Keeping the file's mass instead needs
  +12% and +27% impulse, 3 and 6 or more standard deviations of the certifiers' impulse scatter (§3).
- **The logger adds about 2 points to flight 1's miss.** Its header apogee sits 14–17 m above the smooth trace's apex,
  lifted by a short pressure disturbance at 12.4 s; the real-flights report carries 1.23 m for the logger (§4). A
  warm day would make both logs read 2.6% and 3.5% under true height, which widens both misses.
- **Split** (§5), in points of each logged apogee: flight 1 is about 13 mass or motor, 2 drag and 2 logger; flight 2
  about 22 mass or motor and 10 drag, less 3 for its logged launch tilt. Flight 2 is only partly explained: it shows
  9% to 20% less coast drag per kilogram than flight 1, and on the lighter-rocket reading a drag coefficient (C_D)
  22% to 28% under OpenRocket's, below all 14 coast fits in [flight-derived C_D](flight-derived-cd.md).

## 1. What the stored runs fly

`index.md` names no motor and no mass; the motors come from the stored runs the flight files are named for. Columns
Mass, Motor mass and Thrust of each run's data branch in `rocket.ork` [S1], integrated for this note:

| run | motor | lift-off | without motor | impulse flown | thrust ends | apogee |
|---|---|---|---|---|---|---|
| `maciexl-1-or` | AeroTech I284W | 4.277 kg | 3.722 kg | 599.54 N·s | 2.125 s | 704.59 m |
| `maciexl-2-or` | Cesaroni 601I350-16A | 4.338 kg | 3.722 kg | 600.80 N·s | 1.871 s | 691.648 m |

- **The other seven runs** fly 356–669 N·s on the same 3.722 kg; the highest, a J350W at 825.8 m, is 152 m under
  flight 2's log. All nine fly a 1 m rod at 0°, 2 m/s wind, standard air at sea level, 50.0 cm², coast C_D 0.63–0.65.
- **The override.** The stage carries a mass override of 2.157 kg and a center-of-gravity override of 0.84 m, each
  flagged as not covering the stage's parts, so OpenRocket 24.12 adds the mass to them
  ([the `.ork` page](../format/ork.md#the-values-inside-the-tags)); the only other overrides are the two parachutes'
  (0.1276 and 0.0624 kg). The runs match the parts plus the override to 1 g, so they were saved after it. Reading
  2.157 kg as the whole rocket (2.71 and 2.77 kg at lift-off) needs motors 20% to 30% under their curves to fit the
  logs (§3), so it is ruled out (**Inference**).
- **No ballast or as-flown note.** "payload" is a body tube holding the main parachute; "false part" carries the
  file's one comment, that it stands in for the aft tube so the fins can attach. The dashboard gives no mass.

## 2. The motors against their certificates

Flight 1 flew an I284W, a 38 mm White Lightning reload. Flight 2's 601I350-16A is a real product: a Cesaroni Pro38
five-grain Smoky Sam reload, 601 N·s, 350 N average, adjustable delay to 16 s, CAR-certified [S4].

| motor, source | impulse | propellant | loaded | burn time |
|---|---|---|---|---|
| I284W, Tripoli certification letter, 1999-11-01 [S2] | 607.3 N·s | 315.9 g | not given | 1.94 s |
| I284W, AeroTech's product page [S3] | 590 N·s | 305 g | 519 g | 2.0 s |
| I284W, ThrustCurve file `…3b` (Tripoli 1999 data), flown | 599.54 N·s | 310.0 g | 555.1 g | ends 2.16 s |
| I284W, ThrustCurve file `…39` (Tripoli 1997 data) | 590.83 N·s | 313.6 g | 555.5 g | ends 1.80 s |
| 601I350, Cesaroni, CAR and ThrustCurve file `…13d` [S4], [S5] | 601.0 N·s | 413.5 g | 782 g | 1.71 s |
| 601I350, ThrustCurve file `…0575` (user, 2009), flown | 600.83 N·s | 328.5 g | 616.3 g | ends 1.875 s |

- **What is flown.** Each stored run flies the file its design names by digest; HPR Sim bundles both byte for byte
  [S6], and its catalog's I284W masses (313.6 g, 555.52 g loaded) are 0.45 g over the run's loaded mass: nil.
- **Flight 1's motor term.** The certificate's 607.3 N·s is 1.29% over the curve flown; at +1.57% to +1.63% of
  apogee per +1% of impulse (§3) that is +2.0% to +2.1%, 14–15 m, about 11% of the miss. AeroTech's page, 590 N·s,
  would give −18 m.
- **Flight 2's impulse agrees; its motor mass doesn't.** ThrustCurve flags the user file's masses 21% under the record.
  Impulse over propellant is 150–155 s for three of four sibling Smoky Sam reloads, 148 s at the record's 413.5 g and
  186.5 s at the file's 328.5 g, so the record is the likelier. Flying it (+165.7 g, burned in step with the curve)
  lowers the 1-D model's apogee 4.1% (689.9 to 661.9 m), widening the miss; HPR Sim already warns of such files
  ([#1003](https://github.com/nrdptel/fusionspace-eridanus/issues/1003)). Cesaroni's 275 g burnout mass isn't its own
  782 − 413.5 g.
- **Fingerprints in the logs.** Flight 1 has no accelerometer data (§3); its speed peaks at 1.8–2.0 s, which fits the
  1.94 s burn within 0.1 s of barometric lag. On flight 2 the thrust falls to half at 1.72 s and to a tenth at 1.85 s,
  against 1.59 s and 1.68–1.69 s on both 601I350 files: 8% to 10% longer, about the 9% (one standard deviation)
  burn-time scatter of [hpr-burn-time-scatter](hpr-burn-time-scatter.md). Thrust over mass rises 12.4% from 0.15–0.35 s
  to 1.0–1.3 s, more than a flat curve's burned mass allows: the thrust rose 1% to 6% through the burn (**Inference**).
  No other Pro38 file of 11 fits better (the 649J335 matches the tail, not the rise): the 601I350 label stands.

## 3. What the logs fix: impulse and drag per kilogram

Scaling thrust, mass and drag by one factor leaves every sample unchanged, so a log fixes impulse per kilogram and
drag per kilogram, never mass alone ([drag-impulse identifiability](drag-impulse-identifiability.md) §1).

- **What the logs hold.** The Grissom's Speed is the backward difference of its Filtered Altitude, and its Z
  Acceleration that of Speed (rms 0.08 m/s and 0.19 m/s²): flight 1 has no accelerometer. Flight 2's EasyTimer V2 logs a
  24 g BMI088 at 100 samples a second, with no barometer [S8] pp. 21, 77, 79. Its `accel_x` reads −9.765 ± 0.018 m/s² on
  the pad, 0.4% over g·cos 7.29° (standard g, the logged pad tilt), and −110 m/s² in the boost: the board flew reversed,
  so the forward specific force f is −`accel_x`. It reaches 24 g only at the two ejections.
- **A model of the stored runs.** A vertical point mass flies each run's thrust, motor mass, C_D against Mach and
  reference area in standard air: 702.1 m against 704.59 m (−0.36%) and 689.9 m against 691.648 m (−0.25%). Per
  +1%: lift-off mass −1.37% of apogee, impulse +1.57%, C_D −0.25%; a fit to the design's nine runs gives +1.63 for
  impulse. Flown along flight 2's logged tilt (7.3° on the pad, 14.6° at burnout) the stored run loses 5.5 m, and
  the lighter fitted rocket 30–33 m.
- **Flight 2's burn.** From ignition (−0.05 s) to the specific force's zero (1.79 s), ∫f dt = 180.2 m/s; the stored
  run's (T − D)/m integrates to 138.1 m/s; the log's is 30.5% more. With ∫f dt ≈ (I − ∫D dt)/m̄ and the run's 24 N·s of
  drag impulse, lift-off mass ≈ (I − 24 N·s)/(180.2 m/s) + 0.19 kg: 3.39 kg at 600.8 N·s.
- **Fits to the whole climb** (the `.pf2` before each disturbance, and flight 2's f to 10 s; rms 0.5–1.0 m), each
  with the curve flown, a fitted lift-off mass, a C_D scale on OpenRocket's and a time offset:

| flight and case | lift-off mass | vs the file | C_D scale |
|---|---|---|---|
| 1, `.pf2`, vertical, standard air | 3.825 kg | −10.6% | 0.935 |
| 1, Grissom raw altitude, vertical, standard air | 3.791 kg | −11.4% | 0.952 |
| 1, `.pf2`, flight 2's tilt, standard air | 3.681 kg | −13.9% | 0.988 |
| 1, `.pf2`, vertical, 22.5 °C | 3.712 kg | −13.2% | 0.982 |
| 1, `.pf2`, flight 2's tilt, 22.5 °C | 3.576 kg | −16.4% | 1.021 |
| 2, `.pf2` and EasyTimer, vertical, standard air | 3.565 kg | −17.8% | 0.723 |
| 2, `.pf2` and EasyTimer, logged tilt, standard air | 3.453 kg | −20.4% | 0.735 |
| 2, `.pf2`, logged tilt, 25.2 °C | 3.308 kg | −23.7% | 0.781 |

- **For another impulse I:** m₀ ≈ 3.825 kg + 6.11 g/(N·s) × (I − 599.5 N·s) on flight 1 and 3.453 kg + 5.47 g/(N·s)
  × (I − 600.8 N·s) on flight 2, within 0.01 kg from 0.9 to 1.25 times the curve; logger, tilt and air spread ±3–4%.
- **Keeping the file's mass** needs 673 N·s (+12%) on flight 1 with C_D ×1.05, and 762 N·s (+27%) on flight 2 with
  C_D ×0.94. Tripoli's 2001–04 retests moved certified impulses with a standard deviation of 3.6–4.4 points
  ([hpr-lot-impulse](hpr-lot-impulse.md)): +12% is about 3 of those, +27% 6 to 8 (**Inference**).
- **Flight 2's coast.** Its drag deceleration, 11.0 m/s² at about 158 m/s, is 5% to 7% under the run's drag per kilogram
  scaled by speed squared (11.6–11.8 m/s² at 156–158 m/s). The model fitted in standard air coasts 9.7% under the
  accelerometer; they agree for a ground at about 23 °C, near the logger's 25.2 °C.
- **The flights disagree on drag per kilogram.** Coast C_D over burnout mass, which no impulse choice moves, is 9% to
  16% lower on flight 2 than flight 1 (20% if flight 1 tilted like flight 2). The motors' 0.04 kg burnout difference
  and the warmer day explain about 1% each. On the lighter-rocket reading flight 2's C_D is 0.72–0.78 of
  OpenRocket's, under the 0.84–1.16 of [flight-derived C_D](flight-derived-cd.md)'s 14 coast fits.

## 4. The logger

- **StratoLogger CF.** It converts pressure to altitude "according to the US Standard Atmosphere model"; precision
  ±(0.1% of reading + 1 ft), calibration ±0.05%, 20 samples a second [S7] pp. 2, 47. It finds apogee from
  "instantaneous and smoothed velocity" [S7] p. 2, but doesn't say how the header apogee is formed.
- **Flight 1's header is lifted.** The samples climb smoothly to 2,695 ft at 12.35 s, rising about 37 ft/s, then dip,
  jump 21 ft in 0.05 s and scatter (2,711–2,759 ft, one of 3,454 ft, 2,785–2,798 ft to 13.0 s); by 13.75–14.25 s they
  read 2,716–2,720 ft and descend. Quadratic fits to 10.0–12.35 s put the apex at 2,709–2,713 ft (825.7–827.0 m), and
  the Grissom's smooth trace at 829.2 m. The header's 2,765 ft (842.8 m) is 14–17 m (1.6% to 2.0%) higher.
  **Inference:** the motor's ejection charge, 12.0 s after ignition: a 10 s delay, where the file sets 6 s.
- **What the report carries.** Its rule says the header "leaves out the ejection spike among the samples", and its
  logger uncertainty for flight 1 is 1.23 m (precision, calibration and whole feet) [S6]: the spike is left out, the
  disturbance that lifts the header is not. Flight 2's header is 4.5–5.1 m (0.5%) above fits to its trace.
- **A warm day.** The `.pf2` boards read 22.5 °C (flight 1) and 25.2 °C (flight 2) all the way up. If the air was that
  warm at a standard lapse rate, the true height is 2.6% and 3.5% above the reading, and the stored rocket in that
  air would read 13.5 m and 18.1 m under its standard-air apogee. That widens both misses; humid air does too.

## 5. The split

Steps through the 1-D model, scaled to HPR Sim, in this order; the mass is the fitted one at the curves' impulses.
A + raises the prediction toward the log; percentages are of the header apogee (**Inference** throughout).

| term | flight 1, standard air | flight 1, 22.5 °C | flight 2, standard air | flight 2, 25.2 °C |
|---|---|---|---|---|
| the miss, HPR Sim against the header | −136.5 m (−16.2%) | the same | −285.2 m (−29.2%) | the same |
| air temperature | 0 | −13.5 m (−1.6%) | 0 | −18.1 m (−1.9%) |
| mass (m₀ 3.83, 3.71, 3.45, 3.31 kg) | +107.7 m (12.8%) | +135.0 m (16.0%) | +215.4 m (22.0%) | +250.7 m (25.6%) |
| drag (C_D ×0.935, 0.982, 0.735, 0.781) | +16.6 m (2.0%) | +4.8 m (0.6%) | +99.9 m (10.2%) | +86.5 m (8.8%) |
| launch tilt (EasyTimer) | not logged | not logged | −30.1 m (−3.1%) | −33.2 m (−3.4%) |
| logger header over the smooth apex | +16.5 m (2.0%) | +16.5 m (2.0%) | +4.8 m (0.5%) | +4.8 m (0.5%) |
| left | −4.3 m (−0.5%) | −6.3 m (−0.7%) | −4.8 m (−0.5%) | −5.5 m (−0.6%) |

- **Order:** drag before mass moves 5 m and 51 m from drag to mass. "Left" is about HPR Sim's 0.4–0.6% over the model.
- **Read as motor instead.** At the file's mass, flight 1's mass row becomes +136.9 m of impulse (673 N·s) and drag
  −12.8 m, flight 2's +296.1 m (762 N·s) and +18.7 m. At flight 1's certificate about 15 m of the row is motor; 8% over
  the curve, two standard deviations, still leaves a third of it on mass (**Inference**).

## What this suggests

- **Carry flight 1's header disturbance** in the real-flights report, 14–17 m against the logger's 1.23 m (§4). The
  smooth apex would move flight 1 from −16.2% to about −14.6%: a merged rule's change, which wants a decision first.
- **Name the cause on the accuracy page:** mostly the design file's mass, since the certificates leave little to the
  motors. The rocket flew about 10% to 24% lighter than the file (§3), the opposite sign from the +6.8% median of
  [as-built mass growth](as-built-mass-growth.md).
- **Flight 2's drag per kilogram is now measured** (§3), the drag estimate whose lack kept both flights out of
  [#1436](https://github.com/nrdptel/fusionspace-eridanus/issues/1436)'s diagnostics.

## Open questions

- A weighed mass would split mass from motor on both flights; the repository has none, and the project does no
  outreach. Both days' air and wind are unknown too: no site or date is given beyond the pads' heights in the logs.
- Why flight 2 flew 9% to 20% less drag per kilogram than flight 1, with a C_D below every coast fit on record.
- Flight 1's attitude: it logged none, and assuming flight 2's tilt moves its mass 4% and its C_D scale 5 points.
- Which 601I350 propellant mass is real (413.5 g or 328.5 g), and whether flight 2's longer, slightly rising burn is
  lot, temperature or another reload. NAR's combined motor list returned 403 to a script and the browser.

## Sources

- **[S1]** rlhatcher/rocketry-files at `2ddcaf88`, `macie/` (`macie-xl.ork`, `index.md`, `flights/MRC Summer 26/`:
  both `.pf2`, `-gr.csv`, `-et.csv`, `-or.csv`, the dashboard), <https://github.com/rlhatcher/rocketry-files>, MIT.
- **[S2]** Tripoli Motor Testing, I284W certification letter, 1999-11-01, p. 1 (cite only),
  <https://web.archive.org/web/20050702093517/http://tripoli.org/tmt/new_motors/AT%20I284W%20dec%2002.pdf>.
- **[S3]** AeroTech, I284W page, <https://aerotech-rocketry.com/products/product_6881af1d-e80d-377a-fdb8-80f89dd02b80>;
  **[S4]** Cesaroni, <https://pro38.com/products/p38-5g/601i350-16a/>; both cite only.
- **[S5]** ThrustCurve.org, both motors' records and files, <https://www.thrustcurve.org/api/v1/> (`search.json`,
  `download.json`), and <https://www.thrustcurve.org/simfiles/5f4294d20002e90000000575/>.
- **[S6]** HPR Sim: `crates/hpr-motor/data/`, `validation/reports/public-predictions.md` and `real-flights.md`.
- **[S7]** PerfectFlite, *StratoLoggerCF Users Manual* (PDF of 2014-12-02), printed pp. 2 and 47, PDF pp. 4 and 49 (cite
  only), <https://www.perfectflite.com/Downloads/StratoLoggerCF%20manual.pdf>.
- **[S8]** Garbee and Packard, *The Altus Metrum System: An Owner's Manual* (PDF of 2025-11-19), pp. 21, 77, 79,
  <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>, CC BY-SA 3.0; the manual only, no AltOS source read.
