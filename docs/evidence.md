# What backs each claim

This page lists the gaps the docs state in their own evidence, what would settle each, and the
issue waiting for it.

The pages say plainly when a file reader, a model or a check rests on less than the real thing:

- a format read only from files invented for its tests;
- a value assumed because no sample states it;
- a model checked only against another program.

Each such statement is a row of the register, [`validation/evidence.toml`][register]. A page that
states a gap in one of the check's phrases links its row here, so the gap has a place to be closed. A row short of the
evidence it wants keeps an open issue labeled [`needs-sample`][label] until a real sample or
measurement settles it. [A decision record][adr] set this up.

> **How far to trust it.** This page is a ledger, not a grade. It counts rows by the kind of
> evidence behind them and never adds the kinds into one score. A calibration and a code to code
> comparison answer different questions, and neither stands in for a real flight. The check
> behind it, `cargo xtask evidence`, runs in every build. It checks that a gap names a row, not
> that it names the right one, and it can't see a gap worded otherwise.

The check fails a page that states a gap in one of its 23 phrases ([the list][phrases]) without
linking a row. It fails a row whose page or anchor is gone, and a row short of its wanted kind with
no open issue. It can't see a gap inside double quotation marks or a code block. It skips the pages
about the project's own process: the roadmap, the plan, the writing guide and the release steps. The
gaps it's known to miss, most of them the aerodynamics page's "no measurement", wait in
[#685][misses].

## The kinds of evidence

A row's *kind* says where its evidence comes from. The kinds follow the FDA's guidance on
computational models (2023, §VI.B) and NASA's modeling handbook's referent grades
(NASA-HDBK-7009B, Table 24), which [the decision record][adr] cites. They're categories, not a
scale, apart from one rule: `real` is what every row wants unless a decision record sets less. The
four kinds on [Accuracy](accuracy.md#four-kinds-of-evidence) are a different list: they say how a
model is checked.

| Kind | What it means | Example |
|---|---|---|
| real | A file or a measurement from the device or flight itself | A logger's own download of a flown rocket |
| sibling | A real file from a related device or firmware | Another model of the same maker's altimeter |
| code to code | Another program's answer to the same input | GPX values compared with gpxpy's |
| spec | Built from a published layout, schema or model, and checked on invented inputs | A reader written from a format's manual and tested on files made for its tests |
| calibration | Checked against the data it was fitted to, or seen while it was chosen | Flights compared with the simulation after its models were tuned beside them |
| reasoning | An argument only | A unit inferred from what a rocket can do |
| none | Nothing yet | A format no one has a file of |

The report below has a column only for a kind some row has; today two rows, [G41](#g41) and [G43](#g43), are `sibling`. A row also says
what its evidence doesn't cover (*not checked*). It lists each real sample with its SHA-256 hash
(a fingerprint of the file's bytes) and the test that reads it. It logs each search for better
evidence by date: each place it looked and what it found, so the next doesn't repeat it.

## Sending a sample

If you have a file a row asks for, attach it to the row's issue. Or say there where it can be
downloaded, and under what license. A sample is kept outside the repository, in the `refs/` folder,
which is never committed. The register lists its SHA-256 hash. `cargo xtask evidence --samples`
checks that the file is there with that hash, and that its test reads it without skipping.

That check runs in the maintainer's gate, not in CI. The gate, `scripts/gate.sh`, runs on the
maintainer's machine. It repeats the quicker of CI's commands and adds the checks that read `refs/`
([how a change ships](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CONTRIBUTING.md#how-a-change-ships)).
CI doesn't fill `refs/`, so it doesn't run the check.

Whether you can check a sample yourself depends on where it came from. A file from a source the
[reference lock](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/refs.lock.toml)
pins comes with `cargo xtask refs fetch`, and `cargo xtask refs verify` checks its bytes
([Checking a claim](checking-a-claim.md) shows how). [G37](#g37)'s flight logs are such files,
from RocketPy's repository at the pinned commit. CI's Linux rows fetch them too, each file's
hash checked, into a scratch folder for the tests that read them.

[G23](#g23)'s sample has no entry in the lock. It's a dated capture: ThrustCurve.org's answer to a
search on October 28, 2026. Running the script that recorded it asks the site again, which
answers with today's catalog. So an outside reader can't fetch those bytes again. Without the
file, G23's test skips and passes, as it does in CI.

## The register

<!-- evidence: report; written by `cargo xtask evidence` from validation/evidence.toml; do not edit -->

The register holds 44 rows, as of January 2, 2027.

**By kind.** Each surface's rows, counted by the kind of evidence behind them now:

| Surface | Real · rows | Sibling · rows | Code to code · rows | Spec · rows | Calibration · rows | Reasoning · rows | None · rows | Rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Flight-log readers | 0 | 0 | 3 | 2 | 0 | 3 | 3 | 11 |
| The flight analyzer | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 2 |
| Flight models | 0 | 0 | 1 | 1 | 0 | 2 | 1 | 5 |
| Aerodynamics | 0 | 2 | 3 | 2 | 0 | 1 | 0 | 8 |
| `.ork` import | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 2 |
| Accuracy against real flights | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 2 |
| Fin flutter | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 1 |
| The motor finder | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| Design export | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| The synthetic flights | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 |
| The smoother | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| Flight-log readings' 90% intervals | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| Two logs of one flight on one timeline | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| One logger to a stage on one timeline | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| Ghost files | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| The least-squares fit | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| Public flights predicted first | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 |
| Flight-log readings corrected for a given day's air | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| The desktop app's launch, and its use by hand | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 |
| A simulated flight in a ghost file | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| All | 2 | 3 | 8 | 8 | 9 | 10 | 4 | 44 |

**Short of what's wanted.** 42 of the 44 rows don't yet have the kind of evidence they want. Each has an open issue labeled `needs-sample`, linked in its row below.

**The rows.**

| Row | Surface | Claim | Evidence | Wanted | Issue | Last search |
|---|---|---|---|---|---|---|
| <a id="g1"></a>G1 | Flight-log readers | GPX tracks are read as the GPX 1.0 and 1.1 schemas define them, checked against gpxpy on three invented files. **Not checked:** what a real tracker or phone writes, and what its elevation (`ele`) is measured from. | code to code | real | [#654](https://github.com/nrdptel/fusionspace-eridanus/issues/654) | 2026-12-14 |
| <a id="g2"></a>G2 | Flight-log readers | Paths no sample log reaches are checked by the readers' tests alone: decimal commas, workbooks dated from 1904, a Raven `.FIPa` temperature below zero, an RTx fix at (0, 0). **Not checked:** a real file that takes any of these paths. | spec | real | [#655](https://github.com/nrdptel/fusionspace-eridanus/issues/655) | 2027-01-02 |
| <a id="g3"></a>G3 | Flight-log readers | AltOS radio telemetry is decoded from AltOS's documents for the packet types the samples hold. **Not checked:** the eleven packet types no sample holds, which are left out; the GPS ground speed, climb rate and course, which nothing checks. | spec | real | [#656](https://github.com/nrdptel/fusionspace-eridanus/issues/656) | 2027-01-02 |
| <a id="g4"></a>G4 | Flight-log readers | AltOS `.eeprom` logs are read in formats 1, 6, 7, 14, 15, 16 and 22, with the TeleMetrum v1's converter assumed. **Not checked:** that the TeleMetrum v1's converter measures against the pressure sensor's own supply, which no document states; the TeleMega v4's IMU, which its one sample never ran; 4 of the 14 sample files, with neither an export nor telemetry beside them; formats 5, 9 and 19, refused. | reasoning | real | [#657](https://github.com/nrdptel/fusionspace-eridanus/issues/657) | 2026-12-14 |
| <a id="g5"></a>G5 | Flight-log readers | ARTS2 raw data is timed at 50 records a second, the rate the maker's DataAnalyzer gives every file. **Not checked:** where the file stores its rate, if it does, and a file recorded at another rate. | code to code | real | [#658](https://github.com/nrdptel/fusionspace-eridanus/issues/658) | 2026-12-14 |
| <a id="g6"></a>G6 | Flight-log readers | Some layouts rest on one sample or on no export to compare with: the AltiMAX `.ALS`, the AIM `.xtra` and raw dump, 7 of 63 raw downloads, 5 of 6 RRC3 `.rff` files, and each case of an AltOS CSV re-saved by a spreadsheet. **Not checked:** a second flight of each layout read beside its maker's export; the raw downloads with no export beside them. | code to code | real | [#659](https://github.com/nrdptel/fusionspace-eridanus/issues/659) | 2026-12-14 |
| <a id="g7"></a>G7 | Flight-log readers | Featherweight summaries are checked on their maximum and pad altitude only. **Not checked:** the speeds, accelerations, times and the rest, converted from the unit the file writes and checked against nothing. | none | real | [#660](https://github.com/nrdptel/fusionspace-eridanus/issues/660) | 2026-12-14 |
| <a id="g8"></a>G8 | Flight-log readers | GPS heights are kept in the unit the file writes: a phone app's altitude as written, KML heights the least sure. **Not checked:** each height's unit and what it is measured from, beside a barometric log of the same flight. | reasoning | real | [#661](https://github.com/nrdptel/fusionspace-eridanus/issues/661) | 2027-01-02 |
| <a id="g9"></a>G9 | Flight-log readers | Formats with no sample on terms that let their bytes be tested (CATS's and the others listed) have no reader of their own. **Not checked:** the formats the list names, of which no sample can be tested on its terms. | none | real | [#662](https://github.com/nrdptel/fusionspace-eridanus/issues/662) | 2027-01-02 |
| <a id="g10"></a>G10 | The flight analyzer | Checked on an invented flight of known readings, one real log when fetched, and the synthetic flights the bounds were tuned on: 171 with a barometer logged 43 ways, 153 with three larger transients, 71 with an accelerometer 3 more, the 500 Hz IMU's 38 once more at ±8 g, which 28 of their tops reach; every reading within its bound (`cargo xtask synthetic`). **Not checked:** other real logs, with no truth beside them; flights outside the tuning set; loggers noisier than its six profiles; a high-g part held at its stated range; a quiet part's flat thrust plateau, given only as a floor; accelerometer noise correlated between samples; a canopy's filling time (synthetic canopies open at once). | calibration | real | [#663](https://github.com/nrdptel/fusionspace-eridanus/issues/663) | 2026-12-14 |
| <a id="g11"></a>G11 | The flight analyzer | Reading your own logger by a stated mapping or layout is shown on one invented flight's logger and GPS tracker files. **Not checked:** a real logger's files read by a mapping or layout someone states. | spec | real | [#664](https://github.com/nrdptel/fusionspace-eridanus/issues/664) | 2027-01-02 |
| <a id="g12"></a>G12 | Flight models | Dryden gusts are generated as MIL-F-8785C gives them for aircraft, and no flight uses them. **Not checked:** any rocket flight, for which the model is unvalidated. | spec | real | [#665](https://github.com/nrdptel/fusionspace-eridanus/issues/665) | 2026-12-14 |
| <a id="g13"></a>G13 | Flight models | A dropped booster or middle stage is flown after the split as a point, a mass with only its recovery device's drag. **Not checked:** the whole flight of the dropped part, which is not validated at all. | none | real | [#666](https://github.com/nrdptel/fusionspace-eridanus/issues/666) | 2026-12-14 |
| <a id="g14"></a>G14 | Aerodynamics | Base drag with the motor burning is the whole base's coasting drag. **Not checked:** base drag under power on a hobby rocket; the bases measured around a jet are wind tunnel cylinders' with cold air jets, a 1.5 in body's with solid motors firing at Mach 0.9 and 1.2, and one missile model's in flight; two RM-10 models measured a base thrust from Mach 0.8 to 1.8, which the rule doesn't give. | sibling | real | [#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667) | 2026-12-14 |
| <a id="g15"></a>G15 | Flight models | Thrust about a center of gravity off the axis turns the rocket in HPR Sim, and not in OpenRocket. So do a thrust line or a fin a little off, given to a flight; what each moves is held to RocketPy's. **Not checked:** a flight with a known offset or a known crooked fin, which no hobby flight measures; and how far off hobby rockets are built. | code to code | real | [#668](https://github.com/nrdptel/fusionspace-eridanus/issues/668) | 2026-12-24 |
| <a id="g16"></a>G16 | `.ork` import | A part's roll angle in an `.ork` file turns the way HPR Sim assumes. **Not checked:** which direction OpenRocket turns it. | reasoning | real | [#669](https://github.com/nrdptel/fusionspace-eridanus/issues/669) | 2027-01-02 |
| <a id="g17"></a>G17 | Flight models | The apogee printed for an unstable sustainer rests on how its fins' force grows with the angle, and one such sustainer climbs in HPR Sim and turns over in OpenRocket. **Not checked:** whether an unstable sustainer turns over in a real flight. | reasoning | real | [#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670) | 2027-01-02 |
| <a id="g18"></a>G18 | `.ork` import | An inner tube's automatic outer radius is held to OpenRocket only on fourteen probe designs, and a ring's automatic bore rests on its unit tests. **Not checked:** OpenRocket's values for a real design's automatic radii, which the library's files never cache, and for a ring's automatic bore. | spec | real | [#671](https://github.com/nrdptel/fusionspace-eridanus/issues/671) | 2027-01-02 |
| <a id="g19"></a>G19 | Aerodynamics | RASAero II's exported tables are flown from one real export, to Mach 0.75. **Not checked:** a real export flown faster, checked by unit tests alone; past the export's last angle, and at 0° faster than Mach 1.3, the values are assumed. | spec | real | [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672) | 2027-01-02 |
| <a id="g20"></a>G20 | Flight models | A pushed part leaves through the end the simulator assumes, from the way its body points as it falls. **Not checked:** a measured deployment; the directions are assumptions, not measurements, and for a drogue between the booster and the avionics bay a guess. | reasoning | real | [#673](https://github.com/nrdptel/fusionspace-eridanus/issues/673) | 2027-01-02 |
| <a id="g21"></a>G21 | Accuracy against real flights | Four of the seven altimeters of the public flights compared first are taken as barometric, and the designs' fin edges are guesses. **Not checked:** each of the four altimeters' sensor, none of them calibrated; each design's fin edges. | reasoning | real | [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674) | 2027-01-02 |
| <a id="g22"></a>G22 | Fin flutter | Martin's flutter criterion (NACA TN 4197) places a fin against the line his missile and wind-tunnel wings drew. **Not checked:** a hobby rocket's flutter, but one sighting, its material inferred; that it errs safe, which nothing shows; a glued root's stiffness against a clamp, unmeasured (docs/research/fin-root-mounting-stiffness.md: one through-the-wall fin rang stiffer in first bending; a softer root spring cut tunnel onsets a third or more); four kinds fluttered below HPR Sim's speed in tests: coupled plies (1.06 to 1.45 times the onset, one lab's clamped plates), built-up wings (up to 1.47), soft-edged wings (1.05 to 1.43 or more), swept solid fins (1.17 to 1.42, or 1.80 on one reading); wash-in laminates diverge (up to 3.14 times); none a bound. | spec | real | [#675](https://github.com/nrdptel/fusionspace-eridanus/issues/675) | 2026-12-15 |
| <a id="g23"></a>G23 | The motor finder | The motor finder is replayed on ThrustCurve.org's own searches of three makers, recorded unchanged on October 29, 2026, each record the same, field for field, as in ThrustCurve.org's raw answer of October 28, 2026, and each solid motor's as in the snapshot `hpr-motor` compiles from it. **Not checked:** the tests of fetching one motor on demand, which replay invented answers for cases the real records don't hold; and the in-stock list, recorded on October 1, four weeks before the searches. | real | real | none | 2026-12-04 |
| <a id="g24"></a>G24 | Accuracy against real flights | The simulation's apogees miss 12 public real flights by 9.4% on average and 60 private ones by 10.9%, both outside the 5% target. **Not checked:** a flight held out from every choice of model and every fit, predicted before its log is read. | calibration | real | [#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676) | 2026-12-14 |
| <a id="g25"></a>G25 | Design export | The `.ork` files `hpr convert` writes are checked by opening them in OpenRocket. **Not checked:** whether RockSim opens them. | code to code | real | [#677](https://github.com/nrdptel/fusionspace-eridanus/issues/677) | 2027-01-02 |
| <a id="g26"></a>G26 | Aerodynamics | Drag is compared with the RASAero II curves of RocketPy's example rockets, of which Calisto's is the one real RASAero II export. **Not checked:** a measured drag of any of them; the other curves' rockets, which record no fins or surface finish, so HPR Sim flies stated guesses for them; and the comparison misses past Mach 1.6, where against Calisto's export HPR Sim is within 10% at 8 of the 17 rows from Mach 1.2 to 2.0. | code to code | real | [#678](https://github.com/nrdptel/fusionspace-eridanus/issues/678) | 2026-12-14 |
| <a id="g27"></a>G27 | Aerodynamics | Tube fins' normal force and center of pressure are compared with OpenRocket 24.12's on 14 probe designs and its tube fin rocket. **Not checked:** a measured tube fin's lift, of which none was found, and its center past one weak measurement: Avecilla's 1997 blower-jet test of four small models, on which each code misses the shift from flat fins to tubes by the same RMS, 0.28 against 0.29 in (docs/research/tube-fin-nar-reports.md section 1); which code is right, as OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's at every Mach number; the interference between tubes, an unchecked estimate. | code to code | real | [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679) | 2027-01-02 |
| <a id="g28"></a>G28 | Aerodynamics | A flared body's supersonic normal force rests on one measured flare, and a flare past its corner's limit flies a rule checked against nothing. **Not checked:** a second measured flare; any flare past its corner's limit; the attachment test, a wedge's limit rather than a flare's own; a near-flat flare, read by the older generalized method. | reasoning | real | [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680) | 2027-01-02 |
| <a id="g29"></a>G29 | Aerodynamics | Faster than sound, a boattail takes the shock-expansion method's share for a cylinder in its place plus a wind tunnel's measured increment, and a blunt tip flies the method behind a Newtonian cap. **Not checked:** the boattail's increment on a whole rocket, or outside conical boattails of 4° to 9.5°; a blunt tip, checked on a sphere-cone only. | spec | real | [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681) | 2026-12-14 |
| <a id="g30"></a>G30 | Flight-log readers | The AltiMAX's Excel export keeps its voltages as the file states them. **Not checked:** the voltages, which nothing checks. | none | real | [#682](https://github.com/nrdptel/fusionspace-eridanus/issues/682) | 2026-12-14 |
| <a id="g31"></a>G31 | Flight-log readers | An RRC3's Temperature column that states no unit is kept as written; its Voltages column that states none is read in volts. **Not checked:** the voltage's unit, which is assumed; a file whose voltage can be checked against another record of the same flight. | reasoning | real | [#683](https://github.com/nrdptel/fusionspace-eridanus/issues/683) | 2026-12-14 |
| <a id="g32"></a>G32 | The synthetic flights | The synthetic loggers' noise follows the makers' datasheets and the noise measured on a few public logs, each drawn term tested on its own; the accelerometer's residual bias, the GNSS loop's range, damping and noise, the dropouts, the port's place, the Bosch-class part on two profiles, PerfectFlite's offset and one bench sensor's slow noise on every barometer are assumed, how a charge's gas is spread between the sizes public logs show is assumed too, and the MS5607's error read as a gain, a margin between its datasheet's two rows, is inferred. **Not checked:** a synthetic log as a whole against real logs of the same family: the pad's noise and its correlation, and the ejection pulses. | reasoning | real | [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725) | 2027-01-02 |
| <a id="g33"></a>G33 | The smoother | At burnout, the top speed, apogee and a drawn moment, the smoother's 90% intervals on height and vertical speed hold between 95.7% and 100% of the synthetic flights' truths in the three sets' cells, and at least 91.7% in each logger's, on the 142, 683 and 751 flights smoothed of three sets of 200, 1,000 and 1,000, its rules set with those sets in view; the same flights' logs cut at liftoff, on an assumed pad, hold in every cell too (95.6% to 99.9% overall on A and B, on the logger's own zero). **Not checked:** a real flight's smoothed height and speed against a truth apart from the log, such as a second logger's or a ground tracker's. | calibration | real | [#981](https://github.com/nrdptel/fusionspace-eridanus/issues/981) | 2027-01-02 |
| <a id="g34"></a>G34 | Flight-log readings' 90% intervals | Twelve readings state 90% intervals, and a floor a lower end, fitted on 2,000 synthetic flights. On sets A and B each passes the coverage test or its lower tail (the top speed below its transonic mark; a clipped top near an imposed clip); every probe fails, pooled where a set compares under 400. Heights, top speeds and descent rates miss most over 10 K from standard (#1055, #1061), times and burnout by logger (#1056, #1062); the top acceleration is fitted on its worse part (#1070). **Not checked:** a real flight's readings against a truth from outside the log. The rules for a stuck sensor, a slowing log, a failed parachute and a slow accelerometer met only invented logs. | calibration | real | [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052) | 2027-01-02 |
| <a id="g35"></a>G35 | Two logs of one flight on one timeline | A shared liftoff recovers the clock offset between two logs of one flight, within a bound that held on the synthetic flights. On one real pair, RocketPy's Prometheus flight, it lies about 0.05 s from what the boards' GPS time gives, where an offset of zero would miss by 0.13 s. **Not checked:** a real pair whose clocks differ by more than a fraction of a second; the Prometheus logs both start at the boost, and the GPS reference has no stated error of its own. | calibration | real | [#1088](https://github.com/nrdptel/fusionspace-eridanus/issues/1088) | 2026-12-14 |
| <a id="g36"></a>G36 | One logger to a stage on one timeline | A shared liftoff lines up a logger in each stage of a staged flight, within a bound that held on the 33 of 200 simulated two-stage flights that gave an offset. **Not checked:** a real flight's log from each stage, where a booster's board may read the pad's shock and the separation otherwise. | calibration | real | [#1084](https://github.com/nrdptel/fusionspace-eridanus/issues/1084) | 2026-12-14 |
| <a id="g37"></a>G37 | Ghost files | Each of the 22 real flight logs in RocketPy's repository with an altitude or a GNSS track gives a ghost file as JSON, CZML and glTF, which outside readers read back and hold to each other. **Not checked:** a person looking at one in Cesium or a modeling tool: every check is of the numbers; east and north against the real logs' fixes, only the invented cases and a hand check on three. | real | real | none | 2026-12-04 |
| <a id="g38"></a>G38 | The least-squares fit | Each of the drag scale, impulse scale, wind on logs with a track, and mass has a 90% interval tested on two sets of synthetic flights, seen while its model was chosen. All pass but two, which fail on their lower tails: the drag scale's on set B, where the fitted drag reads high, and the one on the wind toward the east on set A. **Not checked:** a real flight's fit against what was measured apart from the log: a weighed mass, a static test's impulse, a measured wind. Nor how often a track's log holds a second wind the scan misses, between its points or past 12 m/s (27 mph). | calibration | real | [#1104](https://github.com/nrdptel/fusionspace-eridanus/issues/1104) | 2026-12-14 |
| <a id="g39"></a>G39 | Public flights predicted first | Astra's, Andromeda's and Erebus 11's logs are each taken as a barometric altimeter's, and each prediction is read the same way. **Not checked:** each of the three altimeters' make and sensor. | reasoning | real | [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403) | 2027-01-02 |
| <a id="g40"></a>G40 | Aerodynamics | A tangent-ogive nose's pressure drag is the USAF DATCOM's chart from Mach 1.2, joined to the cone's value at Mach 1 by a cubic, set beside OpenRocket 24.12's on an invented probe from Mach 1 to 2 and on the designs of 3 logged flights just past Mach 1. **Not checked:** a measured pressure drag of a tangent ogive between Mach 1 and 1.24; from Mach 1.24 to 3.06 a test scores HPR Sim's nose against measured ones, committed as data. | code to code | real | [#67](https://github.com/nrdptel/fusionspace-eridanus/issues/67) | 2026-12-14 |
| <a id="g41"></a>G41 | Aerodynamics | Below Mach 0.8 a base behind a boattail keeps d_B/d of the flat-base drag, changed on one missile model's measured free flight. **Not checked:** a measured base drag behind a hobby rocket's boattail below Mach 0.8; the one flight checked, the Hermes A-3A drag model's, has a long boattail at a 4.5° angle and is not a hobby rocket. | sibling | real | [#1572](https://github.com/nrdptel/fusionspace-eridanus/issues/1572) | 2026-12-14 |
| <a id="g42"></a>G42 | Flight-log readings corrected for a given day's air | With the pad's temperature given, the apogee height, the top speed and the mean descent rate are corrected for the day's air, with 90% intervals fitted on synthetic flights whose real air's lapse is drawn from 79,753 soundings. On sets A and B each passes the coverage test in each band of the day's air. **Not checked:** a real flight's corrected readings against a truth taken apart from its barometer, on a day well off standard with the pad's temperature measured; the soundings stop at 6 km (3.7 mi) above the field and sample two hours at nine western and plains stations. | calibration | real | [#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782) | 2026-12-08 |
| <a id="g43"></a>G43 | The desktop app's launch, and its use by hand | The app shows an apogee within ten seconds of its first launch and within two of a later one. On rented machines it does on Linux, and not on most Macs and some new Windows machines. On two Macs a blank window took most of a later launch. On new Windows machines nearly all of a slow first launch came before the app's page began, which may still be the app's own. **Not checked:** the launch times on an ordinary Mac, Windows computer and Linux desktop, and a design opened and read there by a person. | sibling | real | [#2237](https://github.com/nrdptel/fusionspace-eridanus/issues/2237) | 2027-01-02 |
| <a id="g44"></a>G44 | A simulated flight in a ghost file | On invented flights, the simulated track matches a log made from the same flight within the noise that log was given, once the clocks' known error is taken out, and that error is inside the bound the file states. On seven public flights' logs the files are read back as laid out. **Not checked:** whether the clocks and the pad are lined up right on a real log, with the liftoff and the pad's place known apart from it; and a flyer using a file in a viewer. | calibration | real | [#2272](https://github.com/nrdptel/fusionspace-eridanus/issues/2272) | 2027-01-02 |

**Due a search.** A row is due one when it has none yet, or its last was more than 30 days before January 2, 2027: none.

**Searches so far.**

- [G1](#g1), October 17, 2026, looked at:
  - the download pages and documents of Featherweight, AltOS, Eggfinder, Missile Works and BigRedBee
  - public repositories of flight logs

  It found no openly downloadable GPX of a real rocket flight. The dedicated trackers write KML, CSV or raw NMEA. GPX comes from phone apps, handheld receivers and mapping tools.
- [G1](#g1), October 20, 2026, looked at:
  - Rocketry Forum thread 135349's attachments, fetched from the forum's attachment links, their GPX files counted for `geoidheight`
  - GitHub code search for GPX files with `geoidheight`, with and without rocketry words
  - OpenStreetMap traces tagged rocket
  - Zenodo, figshare, Kaggle and other data sites
  - phone-app posts (the survey in docs/research/public-logs-evidence-gaps.md)

  It found a source to cite only. Thread 135349 (2016, no terms stated, cached under refs/samples-search/G1) holds four GPX files of an Eggfinder's track of two flights. None has `geoidheight`. Beside them is the receiver's raw NMEA, whose GGA sentences state the geoid separation. GitHub's GPX files with `geoidheight` are everyday phone tracks (#645).
- [G1](#g1), November 22, 2026, looked at:
  - GitHub repositories created or pushed since November 18, 2026, for rocketry, altimeter and tracker terms
  - Kaggle, Mendeley Data, Harvard Dataverse and Dryad, for rocket flight data
  - a web search for tracks from phones flown in payloads and their GPX exports

  It found nothing new: no GPX of a rocket flight. The one new tracker file is a Featherweight tracker CSV (#1088), not GPX.
- [G1](#g1), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - Zenodo records published since November 28, 2026 (18 queries)
  - a web search for GPX tracks from rocket trackers and phone apps

  It found nothing: no .gpx file in any listed repository, and the web search returned projects that log GPS and no track file.
- [G2](#g2), October 17, 2026, looked at:
  - GitHub code search for `.FIPa` and `.rtx` files and semicolon-separated altimeter exports (mDACS, Eggtimer and Blue Raven headers split by `;`)
  - the Harvey Mudd College advanced rocketry course's flight data page (its 11 workbooks fetched)
  - a University of Minnesota course directory (one `.FIPa`)
  - the 1904 date flag, counted in every workbook of the private collection

  It found nothing usable: the one public decimal-comma export found is a SpaceTeam Aachen RRC3 export (2021) in the GPL-3.0 repositories M0WW0M/European-FlightData and catsystems/euroc21-team-data. Its European-FlightData copy is byte for byte a file the private collection already holds. None of 126 private workbooks (copies included) and 11 public course workbooks uses the 1904 date system. No public `.rtx` was found; the Minnesota `.FIPa` (no license) records a June flight.
- [G2](#g2), November 22, 2026, looked at:
  - GitHub code search for semicolon-split AltOS, RRC3 and Blue Raven headers
  - Kaggle, Mendeley Data, Harvard Dataverse and Dryad, for altimeter exports

  It found nothing new: the only semicolon-split RRC3 exports are the Space Team Aachen files already known. No 1904 workbook, `.FIPa` below freezing or RTx fix at (0, 0).
- [G2](#g2), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: code search shows no `.FIPa` file and no rocket `.rtx` file, and no new decimal-comma export turned up. No workbook was opened for the 1904 date system this time.
- [G3](#g3), October 17, 2026, looked at:
  - GitHub code search for `.telem` files: 16 rocketry files in 9 repositories
  - 15 of them downloaded, each line's packet type counted against the AltOS Telemetry document's table
  - each repository's license
  - PSAS's launch repositories

  It found a partial answer: real packets of 3 of the 11 undecoded types under MIT, but no flight and no export beside them. A TeleMega's pad recording is in lunng/HART_CS_2020 (MIT): types 0x08 and 0x09, 538 of each. UCC-Rocket-and-Space-Exploration/CosmoSoft (MIT) holds a TeleMini v3's pad packets (type 0x11), beside an AltosUI CSV of a later flight that a spreadsheet re-saved. Flights with types 0x08, 0x09 and 0x14 exist with no license (Maeswoon/UNHSEDS, with AltosUI's telemetry CSV beside it; AIAANortheastern/KarmanSims; Mines-Rocketry-Club/JEFF-modular-rocket-system). No export found has a GPS ground speed, climb rate or course column.
- [G3](#g3), November 22, 2026, looked at:
  - GitHub code search for `.telem` files and the AltOS header
  - the MIT Rocket Team's public wiki, its flight pages' attachments
  - rocketry repositories new since November 18, 2026

  It found two recorded `.telem` files of a 2019 TeleMega flight on the MIT Rocket Team's wiki (no license stated: cite only). Nearly all their packets are of the five types the samples already hold; the few others look like damaged frames. Nothing of the eleven missing types.
- [G3](#g3), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: code search shows no `.telem` file in a repository pushed since December 14.
- [G4](#g4), October 17, 2026, looked at:
  - the JSON headers of 17 public `.eeprom` files from GitHub code search (`log_format` in `.eeprom`)
  - PSAS's launch repositories (psas/flight_data-2010.06.27, Launch-8, Launch-10 to Launch-14)
  - Mines-Rocketry-Club's flight data

  It found a partial answer, to cite only: PSAS flew a TeleMetrum v1.0 (serial 221) from 2010 to 2013. Its October 17, 2010 and June 30, 2013 files are already in the private collection. A third, in psas/flight_data-2010.06.27 (no license), is an older text-form `.eeprom` beside a table of time, height, speed and acceleration not in AltosUI's CSV layout. No TeleMega v4 file whose IMU ran, and no new file in log format 5, 9 or 19, was found. The other public files are TeleMetrum v2 to v4 (format 7), EasyMini (6 and 14) and TeleMega v6 (22).
- [G4](#g4), October 28, 2026, looked at:
  - GitHub code search for `log_format` in `.eeprom` files, every header of the 44 hits parsed
  - the names `TeleMetrum-v1` and `TeleMega-v4` across GitHub

  It found a lead for the TeleMetrum v1's converter: ISSUIUC/flight-data holds a TeleMetrum v1.2 `.eeprom` in log format 1 with AltosUI's export beside it (no license; cache under refs/ only). No TeleMega v4 file whose IMU ran. Format 5, 9 and 19 samples were found earlier and are listed in the CATS and Juno sample note (docs/research/sample-logs-cats-juno.md); the October 17 search's none was too narrow.
- [G4](#g4), November 22, 2026, looked at:
  - GitHub exact-phrase code search for the `.eeprom` header's log-format field
  - GitHub commits since November 19, 2026 with TeleMega and TeleMetrum terms
  - the MIT Rocket Team's public wiki, its flight pages' attachments

  It found four `.eeprom` files of 2017 and 2018 on the MIT Rocket Team's wiki (no license stated: cite only): three TeleMetrum v2.0 in format 7 and one TeleMega v3.0 in format 15. None is a TeleMetrum v1, a TeleMega v4 or format 5, 9 or 19.
- [G4](#g4), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - Altus Metrum's AltOS page and release notes
  - a web search for TeleMega v7 log format numbers

  It found no format 25 .eeprom: AltOS's newest release is still 1.9.22 (August 25, 2025), whose notes say only 'Support TeleMega v7 .eeprom files'. The format lists the search surfaced are mostly in the maker's GPL source files, which are not read; the handbook's flight-data page answers HTTP 404.
- [G5](#g5), October 17, 2026, looked at:
  - the ARTS2 User Manual V1.0.0 (pp. 7, 9, 16)
  - PSAS's launch repositories for ARTS2 flights beyond the samples (May 31, 2009; June 27, 2010; and October 17, 2010)
  - PSAS's ARTS-2 checklist page
  - web searches for DataAnalyzer documents

  It found a partial answer: the manual says the recording rate is set per flight profile in DataAnalyzer (p. 7). The memory fills in 82 s to 26 min, depending on the rate (p. 9). The sensors are read at 200 Hz whatever rate is recorded (p. 16), so files at other rates can exist. PSAS's 2009 and June 27, 2010 ARTS2 tables (no license) each hold 16,384 or 16,385 records 0.020 s apart. At 200 a second, 16,384 records last 82 s. By inference, the memory holds 16,384 records, and the rates run from about 10 to 200 a second. PSAS's checklist sets 50 Hz in both profiles. No file at another rate, and no document of where the `.odf` keeps the rate, was found. Each sample flight also carried a TeleMetrum, whose liftoff and deployment times could time the ARTS2's records.
- [G5](#g5), November 22, 2026, looked at:
  - a web search for the sample rate of an ARTS2 `.odf` and the DataAnalyzer program
  - GitHub code search for `.odf` files and G-Wiz terms

  It found nothing new: no document giving where the `.odf` keeps its rate, and no second ARTS2 file.
- [G5](#g5), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - a web search for the ARTS2's DataAnalyzer and where its .odf keeps the sample rate

  It found nothing new: no .odf file beyond PSAS's Launch-12 flight already held, and no page that states where the file keeps its rate.
- [G6](#g6), October 17, 2026, looked at:
  - GitHub code search for mDACS's export header
  - listings of team flight data repositories
  - the Harvey Mudd College advanced rocketry course page and its dofpro.org mirror, for AIM XTRA files
  - M0WW0M/European-FlightData, for AltiMAX files

  It found 7 RRC3 `.rff` files in RIT-Launch-Initiative/flight-data (MIT, commit ffa9f44), saved by mDACS version 1.61 from 3 launches in 2023 and 2024. 6 have mDACS's CSV export beside them. 4 of the exports have units typed into their headers by hand, as the team's procedure says. The team's notes record avionics-bay failures in flight on two vehicles. The private collection holds 5 of the exports and none of the `.rff`; all are cached under refs/samples-search/G6/rit-flight-data. AIM `.xtra`: the course page lists 15 `.xtra` files of 2017 beside AIM CSV exports. Every `.xtra` link returned HTTP 404 and the mirror's one link is an empty file; only the CSVs download. AltiMAX: the only public `.ALS` found is the sample already held. A second AltiMAX flight in the same GPL-3.0 repository has its Excel export only.
- [G6](#g6), November 22, 2026, looked at:
  - GitHub exact-phrase code search for the RRC3 export header
  - GitHub code search for `.rff`, `.ALS` and `.xtra` files

  It found nothing new: the new RRC3 files (#683) are CSV exports with no `.rff` beside them, and no `.ALS` or `.xtra` turned up.
- [G6](#g6), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)

  It found nothing new: no .rff, .als or .xtra file in the listed repositories. The AIM .xtra files on the course's bucket (November 26, 2026; no terms stated, so cite only) stand.
- [G7](#g7), October 17, 2026, looked at:
  - GitHub code search for Featherweight's summary header (`Rocket Name`, `Launch time UTC`) in CSV files

  It found 16 summaries in 10 repositories, 3 of them under MIT. RIT-Launch-Initiative/flight-data (MIT, commit ffa9f44) holds two Blue Raven flights, each with its summary, low-rate and high-rate CSVs. It also holds a Featherweight GPS tracker's summary beside its track; RMIT-Hive-Rocketry/GCS (MIT) a Blue Raven summary with both rate CSVs (June 20, 2026). Neither is in the private collection. Lmx154/RL-RocketPy-Notebook (MIT) has a summary and low-rate pair the private collection already holds. The RIT files are cached under refs/samples-search/G7/rit-flight-data.
- [G7](#g7), November 22, 2026, looked at:
  - GitHub code search for Featherweight summary fields in metric units
  - GitHub repositories new since November 18, 2026

  It found nothing new: the one new summary pair (#1088) is in feet, like all the others.
- [G7](#g7), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - a web search for Featherweight summaries in metric units

  It found nothing new: no Featherweight summary outside repositories already held, and no page that states a unit setting.
- [G8](#g8), October 17, 2026, looked at:
  - GitHub code search for Featherweight GPS tracker CSVs (`UTCTIME,UNIXTIME,ALT`, 12 files in 7 repositories) with KML or a barometric log beside them
  - the Harvey Mudd College course page's AIM KML files

  It found two MIT flights each with a tracker file (RIT's a summary CSV, Lmx154's a track), a KML and a Blue Raven barometric log. Their KMLs are `altitudeMode` absolute. One is RIT-Launch-Initiative/flight-data's second airbrake testbed flight (the app's and the desktop's KML). Its two files disagree on the date (April 7, 2026 by the Blue Raven's clock, May 16, 2026 by the tracker's UTC): their pairing has to be shown first. The other is Lmx154/RL-RocketPy-Notebook's Lonestar 2026 flight, whose CSVs the private collection already holds and whose KML is new. Peaks read 3.6% and 3.8% higher on the tracker than on the Blue Raven. The course page's KML links return HTTP 404. Both are cached under refs/samples-search/G8.
- [G8](#g8), November 22, 2026, looked at:
  - GitHub code search for the Featherweight tracker's header
  - a web search for phone-app tracks of rocket flights (phyphox, Sensor Logger, phones in payloads)

  It found one more Featherweight tracker CSV beside a Blue Raven's barometric log of what the repository pairs as the same flight (#1088; no license stated: cite only). That kind of pair is already known; there is still no phone-app track or KML.
- [G8](#g8), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: no phone-app or KML track beside a barometric log of the same flight.
- [G9](#g9), October 17, 2026, looked at:
  - GitHub code search for the Eggtimer ION header, Blue Jay, MicroPeak, EasyMotor, TeleMini, EasyTimer and AltimeterThree files
  - GitHub code search for CATS's `.cfl` and its exports' column names
  - GitHub repository search for flight data collections
  - M0WW0M/European-FlightData

  It found nothing usable for the listed formats. The CATS hits are the GPL-3.0 catsystems/cats-logs and euroc21 files already known. The only new logger files are two Eggtimer Quantum CSVs (lower-case header, GPL-3.0, Skyward's 2022 flight), a device the list doesn't name.
- [G9](#g9), November 22, 2026, looked at:
  - GitHub code search for CATS and the other listed formats
  - Kaggle and Mendeley Data, for flight-computer logs
  - Codeberg's search, which refused the requests

  It found nothing new for CATS or the other listed formats.
- [G9](#g9), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: no usable sample of a format still without a reader.
- [G10](#g10), October 17, 2026, looked at:
  - team flight data repositories on GitHub with a license and a logger's own figures beside its log: RIT-Launch-Initiative/flight-data, RMIT-Hive-Rocketry/GCS, Lmx154/RL-RocketPy-Notebook, AerospaceTeamGraz/RocketFlightData, ISSUIUC/flight-data, curtscraw/osu_rocketry_data

  It found these, under MIT: RIT-Launch-Initiative/flight-data's 6 RRC3 exports beside their `.rff` files, whose summary statistics the team's note describes. RIT's two Blue Raven flights' summaries state the peak, the first burnout's time and each channel's firing time. RMIT-Hive-Rocketry/GCS has a Blue Raven flight with its summary. None is in the private collection but 5 of the RRC3 exports. The other repositories have no license, except Lmx154/RL-RocketPy-Notebook (MIT), whose files the private collection already holds.
- [G10](#g10), November 22, 2026, looked at:
  - GitHub commits since November 19, 2026 with flight-data and altimeter terms
  - GitHub exact-phrase code search for RRC3, AltOS and Featherweight headers

  It found two sets with no license (cite only) where a logger's own figures sit beside its log: Blue Raven flights with their summaries in dreveron10/Data-compare, and RRC3 exports beside a TeleMetrum export of the same flight in osu-bsli/Airbrake-Control-Verification.
- [G10](#g10), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)

  It found one new real log under an MIT repository: AKOSOKA/contrail (LICENSE MIT, added December 4, 2026; its README's License section names the firmware, tools, GUI and PCB files and not the logs), a hobby flight computer's flash log of a 38 mm (1.5 in) flight on a Cesaroni I345 on November 21, 2026 with the board's own state events (BOOST, COAST, APOGEE, DROGUE, MAIN, LANDED) and, in the team's write-up, an RRC3+'s apogee of 191 m (627 ft). The lower tube folded about 0.8 s after liftoff, near the fastest point, and the log survived. It is a partial answer: a custom board, not a maker's family, and the repository's license doesn't name the logs, so they are cited only. Cached under refs/ only.
- [G11](#g11), October 17, 2026, looked at:
  - team repositories whose own flight computer's files come with a stated layout and another record of the same flight: RIT-Launch-Initiative/flight-data, Lmx154/RL-RocketPy-Notebook, curtscraw/osu_rocketry_data, ISSUIUC/flight-data

  It found RIT-Launch-Initiative/flight-data (MIT, commit ffa9f44): the team's airbrake controller writes `data.csv` with units in each column name (`accel_x__m_s2`), a `params.csv` and a raw capture. The airbrake-test README states the files' columns, units and meanings. On the two testbed flights a Blue Raven flew beside it. None of these files is in the private collection; they're cached under refs/samples-search/G11/rit-flight-data. Lmx154's flight computer log with unit-named columns and alignment notes is already held privately; curtscraw/osu_rocketry_data states its units in `data_units.txt` but has no license.
- [G11](#g11), November 22, 2026, looked at:
  - GitHub repositories new since November 18, 2026, for team flight computers
  - Mendeley Data's onboard-computer dataset

  It found nothing new: the new flight computers carry no flight logs, and the Mendeley dataset holds simulated test data only (CC BY-NC).
- [G11](#g11), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: no logger file read by a mapping or layout someone else states.
- [G12](#g12), October 17, 2026, looked at:
  - web searches for measured against predicted dispersion of small and sounding rockets, with the wind measured
  - web searches for Dryden or other turbulence models checked against rocket flights
  - the team repositories found for the rows above, for wind records beside their logs

  It found nothing usable: the dispersion work found is simulation or wind-weighting studies. No team repository found holds a measured wind profile beside its flight logs.
- [G12](#g12), November 22, 2026, looked at:
  - a web search for hobby flights with an anemometer, radiosonde or pibal wind beside the log
  - Harvard Dataverse and Mendeley Data, for rocket flight data
  - the arXiv index, for sounding rockets with measured wind

  It found nothing new: no hobby-class flight with a wind measured beside it.
- [G12](#g12), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - web searches for a measured wind (tower, pibal, station gusts) beside a logged flight

  It found nothing that meets the want: no wind record beside a flight log in any listed repository, Zenodo record or arXiv paper.
- [G13](#g13), October 17, 2026, looked at:
  - GitHub repository and code search for staged flights with the booster's own log
  - ISSUIUC/flight-data
  - Minnesota Space Grant's Midwest Rocketry Competition reports, whose rockets drop a booster after burnout

  It found a partial answer, to cite only: ISSUIUC/flight-data (no license) holds booster logs of two two-stage flights with the sustainer's beside them. On November 18, 2023 they're two StratoLoggers; on March 23, 2024, a TeleMega v6 `.eeprom` with a CSV export beside it. There are also files named for a booster alone (October 1, 2023). Every booster file checked is already in the private collection, and no design file was found. The competition's reports describe booster descents but link no log.
- [G13](#g13), November 22, 2026, looked at:
  - GitHub repositories new since November 18, 2026, for two-stage terms
  - a web search for 2026 competition technical reports on staged flights

  It found nothing new: the one new two-stage repository, an altimeter design study, says it had no altimeter logs and flies simulations only.
- [G13](#g13), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - the club repository AerospaceNU/rocket-flight-data's commits since December 4, 2026
  - NACA TN 3739 (NTRS 19930084525)

  It found nothing that meets the want: the new Carby V4 directory (GPL-3.0) names a booster and a sustainer but lists one K1800 motor and its four boards' logs peak within 20 m (66 ft) and fall together, and TN 3739 (public use permitted) tracks the Nike-Deacon's upper stage only.
- [G14](#g14), October 17, 2026, looked at:
  - Craven, College of Aeronautics Report 129 (1960): its record and full text at Cranfield
  - NACA free-flight reports on base pressure with rocket motors burning, by web search
  - measurements of base pressure on hobby rockets in flight

  It found nothing beyond the October 17, 2026 power-on base drag note. Craven's record describes a subsonic stream with a supersonic jet at a jet-to-base diameter ratio of 0.1875. There, slight under-expansion raises base pressure and higher stagnation pressure lowers it again. Its full text returned HTTP 403. No measurement on a hobby rocket under power was found.
- [G14](#g14), November 19, 2026, looked at:
  - NACA and NASA reports on subsonic base drag with a rocket jet, on the NASA Technical Reports Server
  - the project's research notes on power-on and hot-jet base drag

  It found one free flight whose base drag curves, power on and power off, run below Mach 0.8: NACA RM SL55F15's Hermes A-3A drag model A(1), whose base drag under power is more than twice its power-off value. HPR Sim's rule, its motor case wider than its base, leaves none and reads low; given the nozzle exit it reads high, as the whole base does. It is now a validation reference (validation/fixtures/aero/base-drag-under-power.json). Its jet is overexpanded and carries jet vanes, and its base is behind a long boattail, so it is not a hobby rocket's. No measurement on a hobby rocket under power was found.
- [G14](#g14), November 22, 2026, looked at:
  - archive.org's mirror of DTIC reports, by plume, jet, base-pressure and boattail titles
  - a web search of DTIC and NTRS for base pressure behind a burning motor
  - the CORE index, for boattails with a rocket jet

  It found Rubin, MICOM RD-TR-71-17 (1971; DTIC AD0730669; US Government work, approved for public release): tunnel base pressures from Mach 0.5 to 1.2 behind boattails and flares against thrust coefficient, with cold-air jets. The jets are cold, so it meets the want only in part.
- [G14](#g14), December 14, 2026, looked at:
  - NASA NTRS's public API and report numbers (free-flight and tunnel base-pressure and boattail reports)
  - DTIC reports through archive.org's mirror

  It found two reports new to the notes, partial: NACA RM L55L21 (Falanga, 1956, https://ntrs.nasa.gov/citations/19930089157; public use permitted), free flights of bodies with a boattail angle of 7.5° and simulated turbojet-exhaust motors, Mach 0.83 to 1.70, plotted; and BRL Memorandum Report 1983 (Huerta, 1969, https://archive.org/details/DTIC_AD0855156; approved for public release), a tunnel test with simulated base rocket exhaust at Mach 2.50 to 3.50. Neither burns a solid motor. Cached under refs/ only.
- [G15](#g15), October 17, 2026, looked at:
  - web searches for flight tests of rockets with a measured lateral center-of-gravity offset or mass asymmetry and their drift under thrust

  It found nothing usable: only simulation and dispersion analyses, none a logged flight with a known offset.
- [G15](#g15), November 22, 2026, looked at:
  - a web search for model rockets flown with a lateral center-of-gravity offset or thrust misalignment
  - the arXiv index, for rockets with thrust misalignment or center-of-mass offset
  - Indonesia's BRIN repository, for center-of-gravity offset studies

  It found nothing new: the hits are 1960s sounding-rocket roll studies and a calculation-only paper, with no logged calm flight.
- [G15](#g15), December 24, 2026, looked at:
  - web searches for rockets flown with a measured fin misalignment, and for as-built fin angles beside logged roll

  It found nothing a hobby flight can be held to. Rosser, Newton and Gross measured thrust-line offsets on non-spinning wartime rounds, which explained about two-thirds of their spread (the thrust misalignment note). A NASA memorandum on four Aerobee 150 flights (NTRS 19660029199) gives each one's measured thrust-line offset, a few millimeters at most, and its average fin cant beside its roll rate. Those are spun, liquid-fueled sounding rockets that flew past Mach 3, and it gives no drift or fin-by-fin angle.
- [G16](#g16), October 17, 2026, looked at:
  - OpenRocket's user guide (basic rocket design page) and wiki
  - openrocket/openrocket issues found by searching for angle, rotation, rail button and mirror (#940, #1548, #1640)

  It found a partial answer: #940 puts 0 degrees at the top of the rocket and #1548 discusses pods' angles with rear-view pictures. No source states which way the angle turns. The OpenRocket 24.12 jar, run on a probe with one part turned by a known angle, remains the way to settle it. This search didn't run it.
- [G16](#g16), November 22, 2026, looked at:
  - OpenRocket's GitHub issues, pull requests and discussions, for rotation and radial-direction terms
  - OpenRocket's user guide and its `.ork` file specification on Read the Docs

  It found nothing new: the file specification defines `radialdirection` only as an angular direction, and no issue, pull request or page says which way a positive angle turns.
- [G16](#g16), January 2, 2027, looked at:
  - OpenRocket's issues and pull requests updated since December 18, 2026
  - a web search for the direction of OpenRocket's fin rotation angle

  It found nothing: no page or issue found says which way a positive angle turns.
- [G17](#g17), October 17, 2026, looked at:
  - web searches for logged two-stage flights whose sustainer went unstable after the split
  - The Rocketry Forum staging threads
  - Spaceport Rocketry's staging guide
  - a 2018 UTN Haedo stage-separation paper (rtyc.utn.edu.ar, article 101)
  - the private collection's design and log catalog, counted only

  It found nothing usable: the forum threads found describe sustainers that didn't light. The UTN paper is a wind-tunnel study of a first stage, CC BY-NC 4.0, with no flight. The private collection holds 148 flights of designs with two or more stages that carry a log. None is yet screened for a sustainer unstable after the split. No flights of one design off both a rod and a rail were found.
- [G17](#g17), November 22, 2026, looked at:
  - a web search for two-stage flights with an unstable or tumbling sustainer
  - WPI's rocketry club files, in the Wayback Machine
  - the arXiv index, for high-power and student rockets

  It found nothing usable: WPI's 2022 Spaceport America Cup failure report is a breakup at burnout, not an unstable sustainer.
- [G17](#g17), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - OpenRocket's issues and pull requests updated since December 18, 2026

  It found nothing: no logged unstable sustainer and no rod-against-rail comparison.
- [G18](#g18), October 17, 2026, looked at:
  - the private collection's 714 .ork files (copies included), opened and counted for inner tubes and centering rings set to `auto`

  It found that no file holds OpenRocket's computed radii, as the issue says, but the designs exist. 43 files have an inner tube with an automatic outer radius (43 tubes), 446 have rings with an automatic bore (1,179 rings), 35 have both. Reading OpenRocket's own values needs its jar run on them as an oracle. A GitHub code search is no help, as .ork files are zipped.
- [G18](#g18), November 22, 2026, looked at:
  - OpenRocket's `.ork` file specification on Read the Docs, for `auto` radii
  - OpenRocket's GitHub issues on automatic diameters (1652 and 871)
  - OpenRocket's rocket design pages on Read the Docs

  It found text only, no values: the specification writes `auto` for the radii with no computed value, and an issue of 2022 says in words that a ring's automatic diameter inside a transition follows its inner wall.
- [G18](#g18), January 2, 2027, looked at:
  - OpenRocket's issues and pull requests updated since December 18, 2026

  It found nothing: no issue gives an automatic inner-tube radius or ring bore (one new issue is about a mass object's packed length).
- [G19](#g19), October 17, 2026, looked at:
  - GitHub code search for .CDX1 design files and RASAero II's export header ("CD Power-Off" with "CN Potential", "CA Power-Off", extension:csv)
  - the repositories found: anbanpillay/ASRI-PyROPS, rkuhlf/rocket-simulation, activecontrols/Propulsion, stanford-ssi/rockets-irec, spaceconcordia/rocketry-performance, AIAANortheastern/KarmanSims
  - the private collection's RASAero designs, counted only

  It found a partial answer: anbanpillay/ASRI-PyROPS@76cd2a46 holds a RASAero II CSV export (rocketpy_migration/data/aerodynamics/rasaero_data.csv) to Mach 5 at angles of attack of 0°, 2° and 4°. Its workbooks Inputs/RASAeroII15 Detailed.xlsx and RASAeroII15.xlsx hold RASAero II output at angles of attack of 0° to 15°, 20° and 25° at Mach 0.1, 0.5, 1.1, 2 and 5. These would check the values assumed past an angle of attack of 4°, and at 0° faster than Mach 1.3. No license, so cite only; no flight log with them. The other exports found hold an angle of attack of 0° only. The private collection has 76 RASAero design files (copies included) and no exports. 12 of their flights carry a log, a few of them past about 255 m/s (837 ft/s) by a plausible logged speed. So RASAero II exports of them would meet the row.
- [G19](#g19), November 22, 2026, looked at:
  - the MIT Rocket Team's public wiki, searched for `.CDX1` attachments and flight data
  - GitHub code search for the RASAero export column `CA Power-Off`
  - a web search for RASAero II set beside flight data

  It found a RASAero II design beside logs of a supersonic flight: the MIT wiki's Hermes Flight 1 page attaches `hermes.CDX1`, a TeleMetrum `.eeprom` and a Raven `.FIPa` of a 2018 flight its postflight review gives as Mach 1.7 (no license stated: cite only). The design is not yet checked as flown, the motor is team-built, and a `.CDX1` is a design, not an export. A RASAero export to 20° added to NUSTARS/launch-vehicle on November 19, 2026 is of a vehicle not yet flown.
- [G19](#g19), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing that meets the want: no new RASAero II export beside a log of the same vehicle.
- [G20](#g20), October 17, 2026, looked at:
  - web searches for measured deployments: onboard video or accelerometer traces of ejection, nose cone and drogue separation
  - student post-flight reports (Stanford SSI wiki, NAU capstone)
  - Rocket Reviews ejection tests
  - the private collection's logs, counted only

  It found nothing usable: the reports describe outcomes, not which end each part left through. The private collection has 227 logs (copies included) on 94 flights with tilt, gyroscope or orientation channels (Blue Raven, AltOS and team loggers). They show how a body pointed at deployment, not which end a part left through, and there's no video.
- [G20](#g20), November 22, 2026, looked at:
  - a web search for deployments recorded by a camera or an IMU on each section
  - WPI's 2022 Spaceport America Cup failure report, in the Wayback Machine
  - Mendeley Data and Harvard Dataverse, for rocket flight data

  It found nothing usable: WPI's report times a separation at speed from ground photos and telemetry, a failure rather than a charge deployment logged on each part.
- [G20](#g20), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - a web search for onboard video of deployments
  - frames of one flight's onboard video

  It found one film, partial: https://github.com/bjornhbengtsson/Mahony-Attitude-Filter-Maiden-Flight (media/onboard_raw.mp4) shows the airframe parting behind an aft-looking camera and the recovery gear paying out from that break. No design is published and the media are not licensed.
- [G21](#g21), October 17, 2026, looked at:
  - CATS's EuRoC 2023 team data (github.com/catsystems/euroc23-team-data, GPL-3.0) and the CATS Vega paper (arXiv 2511.04725, ESA symposium 2024), for Cavour, Genesis and Lince
  - EPFL Rocket Team's repositories (EPFLRocketTeam/BellaLui, MorgesHAB/ERT2020GS) and RocketPy's Bella Lui data, for Bella Lui

  It found a partial answer: the Vega paper (§2.4, p. 3) says its one-axis Kalman filter trusts the IMU most during the burn. As the speed falls in the coast, the filter weights the barometer more, so a Vega height near apogee rests mostly on its barometer. The euroc23 ground-station CSVs give only altitude and velocity, and the raw .cfl logs' layout is published only in GPL code. EPFLRocketTeam/BellaLui (no license, cite only) has driver folders for a BME280 barometer and a BNO055 IMU on the 2020 flight computer. Nothing says which made the logged height; no fin-edge drawings were found for any of the four.
- [G21](#g21), November 22, 2026, looked at:
  - an EPFL master's thesis on guidance and control (de Lajarte, 2021)
  - the EPFL Rocket Team's GitHub organization
  - RocketPy's notebooks for the four teams' flights

  It found a partial answer for one team: the thesis says the EPFL team's 2020 avionics logged barometric altitude at 16.7 Hz from BME280 barometers, for a different flight than the public log's; the public log's rate is consistent with that. Nothing new for the other three.
- [G21](#g21), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found nothing new: no team or maker document names the four altimeters' sensors.
- [G22](#g22), October 17, 2026, looked at:
  - web searches for measured flutter of hobby-size fins (wind tunnel, ground test, logged failure)
  - Cal Poly's 2013 Fin Flutter Analysis (digitalcommons.calpoly.edu/aerosp/109)
  - a 2008 WPI project report
  - Dinulović et al., FME Transactions 50(3) 2022 and Aerospace 11(1) 2024 (doi 10.3390/aerospace11010026)
  - the same group's Materials 2025 test of 3D-printed PLA plates, cited in the hardware line's note

  It found a candidate: Dinulović, Rašuo, Slavković and Zajić, 'Flutter Analysis of Tapered Composite Fins: Analysis and Experiment', FME Transactions 50 (2022) 576 to 585. In its Table 4, p. 583, five clamped e-glass fins fluttered at 19.6 to 21.5 m/s (64 to 71 ft/s) in a wind tunnel. They're 0.65 mm (0.026 in) thick, 180 mm (7.1 in) root, 90 mm (3.5 in) tip, 262 mm (10.3 in) span. The paper evaluates TN 4197's speed on thickness over the mean chord and an effective shear modulus of 7.96 GPa. That gives 15.3 m/s (50 ft/s), 21.9% to 28.8% below. HPR Sim's reading, thickness over the root chord, gives about 10.7 m/s (35 ft/s) at sea level on that modulus, 45% to 50% below. Both are on the safe side for the speed, on that one fin, which HPR Sim's deciding check (Martin's figure 3) doesn't score yet. The paper is copyright the Faculty of Mechanical Engineering, Belgrade, all rights reserved, so cite only. Its fins are clamped plates at low speed, not fins glued to a tube. The Materials 2025 plates, which fluttered at about 10 to 12 m/s (33 to 39 ft/s), are the same group's, so not an independent test. The Cal Poly report found no measured flutter speed, and the WPI report says flutter wasn't tested. The 2024 Aerospace article (CC BY) couldn't be reached (HTTP 403).
- [G22](#g22), November 22, 2026, looked at:
  - the CORE index, for titles with fin flutter
  - the Aviation journal (Vilnius Tech), its 2025 fin flutter paper
  - the TU Delft repository, for rocket fin aeroelasticity

  It found nothing new: Ekadj et al. 2025 (doi 10.3846/aviation.2025.25310, CC BY 4.0) computes flutter speeds and measures only modal frequencies by hammer test.
- [G22](#g22), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - NASA NTRS by title for rocket-propelled flutter vehicles
  - web searches for measured flutter on rocketry fins and for 2026 papers

  It found nothing that meets the want: NACA's 1948 to 1950 rocket-propelled flutter flights (RM L7J08, L7J20, L8C24, L50C03a; public use permitted, not cited here) fly aircraft-type wings, not fins of hobby materials. Titles only were checked.
- [G22](#g22), December 15, 2026, looked at:
  - the root-mounting note, docs/research/fin-root-mounting-stiffness.md, for a glued root against a clamp
  - the laminate note, docs/research/laminate-fin-flutter-onsets.md, for coupled plies and wash-in divergence

  It found the sources of this row's root-spring, coupled-ply and wash-in figures, each a tunnel or bench test of clamped or spring-mounted plates, wings and elevators; neither note holds a hobby rocket's fin glued to the outside of a tube beside the same fin clamped, so the want stands.
- [G23](#g23), October 20, 2026, looked at:
  - ThrustCurve.org's pages, for a license on its motor records: the site's footer, its API and contribute pages
  - the site's own source repository, JohnCoker/thrustcurve3, with its API client
  - GitHub's other copies of the site's data

  It found no license for the motor records (the home page reserves all rights; the API page states none). A lead: JohnCoker/thrustcurve3 (ISC, commit 3325878d, cached under refs/samples-search/G23) holds a 2016 sample dump of 280 real motor records and 411 curve files. The records have the fields the stand-ins leave out, and each curve file its own class (104 public domain, 16 free, 291 unmarked). ISC grants rights in 'this software', so using the records is a licensing question.
- [G23](#g23), October 28, 2026, looked at:
  - ThrustCurve.org's contribute, API and privacy pages and its full-text site summary
  - openrocket/motor-database and JohnCoker/TCTG

  It found no openly licensed motor database. The only license statement is the contribute page's class for each file, which the API doesn't return; openrocket/motor-database (GPL-3.0) points other projects to the API.
- [G23](#g23), October 29, 2026, looked at:
  - ThrustCurve.org's API: the searches of AeroTech, Cesaroni Technology and Loki Research the tests replay

  It found the three answers, of 307, 296 and 60 records, now committed unchanged as published facts with ThrustCurve.org's credit. Each solid motor's record is the same, field for field, as in the October 28 snapshot `hpr-motor` ships; AeroTech's seven hybrids are not in that snapshot, which holds solid motors only.
- [G23](#g23), December 4, 2026, looked at:
  - ThrustCurve.org's plain-text guide for programs and swagger.json (v1.0.4)
  - the commit lists of JohnCoker/thrustcurve3 and openrocket/motor-database since October 28, 2026

  It found no license for the motor records: swagger.json still names ISC for the API; its class for each data file (PD, free, other) is unchanged, and no license for the records as a whole appears. Its plain-text guide for programs (rewritten November 19, 2026) asks callers to cache answers 24 hours or more, stay under one request a second and quote `source_url`, and says its HTML pages sit behind Cloudflare's bot protection. No commit title names a license for the records: thrustcurve3's change the site and its API, motor-database's are its weekly cache updates.
- [G24](#g24), October 17, 2026, looked at:
  - public pairs of a design and a log not yet used
  - CATS's EuRoC 2021 team data (github.com/catsystems/euroc21-team-data, GPL-3.0)
  - GitHub repository and code searches for EuRoC designs (extension:ork)
  - the private collection's catalog, counted only

  It found a partial answer: three loggers' records of one 2021 flight in euroc21-team-data@ef54912c (STA-CARL2: AltiMAX, RRC3, Eggtimer). No design file was found for it. The private collection pairs a design with a parsing log on 339 flights, 53 of them compared so far. So the samples a held-out set needs exist. RIT-Launch-Initiative/flight-data (MIT) also holds public pairs: `rocket.ork` designs beside their Featherweight flight logs and an OpenRocket simulation export (2026/AirbrakesL1Tests). What's missing is the held-out protocol: a set fixed and predictions written before its logs are read.
- [G24](#g24), November 22, 2026, looked at:
  - the MIT Rocket Team's public wiki, its flight pages
  - GitHub code search for RASAero and flight terms
  - university teams' GitHub organizations (EPFL, Faraday, BME)

  It found two candidates with no license stated (cite only), not yet checked as flown: the MIT wiki's Raziel Flight 2 (2017) with an OpenRocket design saved the day before and two loggers' files, and Virgo Flight 1 (2017) with a design and a TeleMetrum file. No apogee was read.
- [G24](#g24), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - the repositories of the leads found December 4, 2026, rechecked for licenses

  It found one openly licensed design and log pair: Sxtvrn/Lynk-V1 (code MIT; designs, simulation and data CC BY 4.0), a 56 mm (2.2 in) model rocket on a TSP F35 with an OpenRocket file, the motor file and two flights' barometric logs whose time column is synthetic. The flights reach 41% and 47% of the apogee the README's OpenRocket run gives, and the README compares the two after the flights, so neither was predicted blind and both fall far short. Cached under refs/ only. The leads found December 4, 2026 still state no license.
- [G25](#g25), October 17, 2026, looked at:
  - Apogee Components' RockSim information page
  - OpenRocket's documentation and wiki on importing and exporting
  - The Rocketry Forum threads on RockSim and OpenRocket files

  It found nothing usable: no source says whether RockSim opens .ork files. OpenRocket's documents describe only OpenRocket writing RockSim's .rkt files. The maker's page offers RockSim 11 for Mac and Windows with a 30-day trial, so the check needs RockSim itself run on files `hpr convert` wrote.
- [G25](#g25), November 22, 2026, looked at:
  - Apogee's RockSim information and FAQ pages
  - OpenRocket's features page on Read the Docs, its comparison with RockSim
  - a web search for RockSim importing `.ork`

  It found a statement that doesn't meet the want: OpenRocket's comparison lists RockSim 10's file formats as RKT only, and Apogee's RockSim 11 pages name no `.ork` import.
- [G25](#g25), January 2, 2027, looked at:
  - Apogee's RockSim version history
  - a web search for the RockSim 12 trial

  It found nothing new: the history still ends at 12.0.0 (November 10, 2026), which says RockSim opens `.ork` files; no file HPR Sim wrote has been opened in it.
- [G26](#g26), October 17, 2026, looked at:
  - GitHub code searches for RASAero design files of RocketPy's example rockets (Valetudo, Calisto, Juno III, extension:CDX1)
  - RocketPy's data/rockets folder
  - RocketPy-Team/RocketPaper (MIT)

  It found a partial answer: no RASAero design file or measured drag curve of any of them was found. RocketPaper@23d9271d holds Valetudo's real RRC3 log (Valetudo_RRC3/RRC3_original.csv, MIT, with a note that some values make no sense). Valetudo's RASAero II curve is one of those compared, and a drag could be inferred from its coast once its mass and motor are settled.
- [G26](#g26), November 22, 2026, looked at:
  - a web search for drag measurements or RASAero II reports on Projeto Jupiter's Juno III and Valetudo
  - RocketPy's example pages for its rockets
  - the arXiv index, for model rocket aerodynamics

  It found nothing new: only RocketPy's own example pages.
- [G26](#g26), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - web searches for RASAero II exports and measured drag of Calisto, Valetudo, Juno III and Prometheus

  It found nothing new: the RASAero files in new repositories are other rockets', and the web search returned RocketPy's own example pages and teams' lookup tables.
- [G27](#g27), October 17, 2026, looked at:
  - web searches for wind-tunnel or flight measurements of tube fins' normal force and center of pressure (NARAM R&D reports, DTIC, NTRS)
  - PSAS's fin design references
  - the private collection's .ork files, counted only

  It found no wind-tunnel or flight measurement of a tube fin's lift or center. The private collection has 8 .ork files (copies included) with a tube fin set. 1 of their flights has a parsing log, which can check an apogee but not the lift or center.
- [G27](#g27), November 3, 2026, looked at:
  - the NAR R&D reports on tube fins: Avecilla (1997), Rangitsch (2002), Staab (2012), VanMilligan (2013) and two with no usable number (docs/research/tube-fin-nar-reports.md)

  It found one weak measured center of pressure, Avecilla's blower-jet test of four small models, which tells neither code from the other; no measured normal force. Staab's flights measure the drag, #228's.
- [G27](#g27), November 22, 2026, looked at:
  - the CORE index, for tube-fin and tubular-fin titles
  - NC State's undergraduate fin-configuration tunnel page
  - archive.org's mirror of DTIC reports, by ring-tail, annular and lattice-fin titles

  It found nothing new: the NC State low-speed test publishes no data and doesn't say it tested tube fins.
- [G27](#g27), January 2, 2027, looked at:
  - Zenodo, arXiv, archive.org and Figshare records since December 14, 2026
  - OpenRocket's issues and pull requests updated since December 18, 2026
  - a web search for tube-fin tunnel tests

  It found nothing: no measured tube-fin lift or center of pressure. NASA's report server did not answer and was not searched.
- [G28](#g28), October 17, 2026, looked at:
  - NTRS, for reports on flared bodies
  - NASA TM X-653 (Jorgensen, Spahr and Hill, 1962)
  - NASA TM X-30 (Kirk and Chapman, 1959)
  - NACA RM A57I30 (Dennis, 1957)
  - NACA RM L57J29 (Kehlet, 1958)
  - the Redstone Arsenal reports TM X-30 draws on

  It found candidates, all US government work, public use permitted. TM X-653 measured normal-force slope and center of pressure of sharp and blunted cone-cylinders with 10° and 20° conical flares. Its range is Mach 0.60 to 5.82 (figs. 4 and 6). Its 20° flare separated at Mach 1.20 and 1.37 (fig. 7), below the speed where a 20° wedge's shock attaches. So it covers a flare past its corner's limit. TM X-30 gives flare-alone normal-force slopes and centers for 80 cone-cylinder-flare bodies with flares of 5° to 20° at Mach 2.18, 2.81 and 4.04. It sets them beside the second-order shock-expansion method. RM A57I30 measures flares at Mach 3.0 to 6.3; RM L57J29 has no force data. The Redstone reports 6R3P, 6R3N2 and 6R3N1 weren't found online.
- [G28](#g28), November 22, 2026, looked at:
  - archive.org's mirror of DTIC reports, by flare, flared-body and skirt titles
  - the CORE index, for plumes on boattail and flare bodies

  It found Washington and Humphrey, MICOM RD-TM-69-11 (1969; DTIC AD0699359; US Government work, approved for public release): tabulated surface pressures at angle of attack, Mach 1.75 to 4.5, on 4°, 6° and 8° conical flares behind a cone-cylinder, which integrate to a normal force. A second measured flare; none is past its corner's limit.
- [G28](#g28), January 2, 2027, looked at:
  - Zenodo, arXiv, archive.org and Figshare records since December 14, 2026

  It found nothing new on a flare. NASA's report server did not answer and was not searched.
- [G29](#g29), October 17, 2026, looked at:
  - NTRS, for measured supersonic forces on boattailed and blunt-nosed bodies
  - NACA RM A52E22 (Dennis and Cunningham, 1952)
  - NASA TM X-653 (1962)
  - NASA TN D-916
  - NACA RM E54B11 (Moskowitz and Jack, 1954), which the project already holds

  It found candidates, US government work, public use permitted. RM A52E22 tabulates lift, drag and moment against angle (tables V to VIII) for 3/4-power and 1/2-power blunt bodies of fineness 3 and 5. They're at Mach 2.75 to 5.00, blunt tips that aren't sphere-cones. RM E54B11's table I gives pressure coefficients by meridian at 3° and 9° over four boattails at Mach 3.12. The boattail's own share of the normal force can be integrated from it, though the project uses it only for drag. TM X-653's blunted nose is another sphere-cone.
- [G29](#g29), November 22, 2026, looked at:
  - archive.org's mirror of DTIC reports, by boattail and nose-bluntness titles
  - AEDC's boattail static-stability reports
  - a BRL report on small nose bluntness

  It found two reports (US Government work, approved for public release). AEDC-TR-75-40 (DTIC ADA013795), Fig. 6: measured normal-force slope and center of pressure from Mach 0.5 to 2.5 for one-caliber boattails of 0° to 7.5°. BRL-MR-3535 (DTIC ADA171734): normal force and center of pressure at Mach 3.02 with sharp, flat and hemispherical tips. Both as plots.
- [G29](#g29), December 14, 2026, looked at:
  - NASA NTRS by title and report number (blunt-tip cones and ogives, boattails)
  - DTIC reports through archive.org's mirror
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)

  It found one report new to the notes, partial for the blunt tip: NASA TM X-199 (Coltrane, 1959, https://ntrs.nasa.gov/citations/19980227823; public use permitted), free flights of a blunt-tipped 10.7 degree cone and a blunt-tipped ogive-cylinder with a 20 degree flare, Mach 0.30 to 2.85, normal-force slope and aerodynamic center plotted. Nothing for the boattail. Cached under refs/ only.
- [G30](#g30), October 17, 2026, looked at:
  - GitHub code search for flight-log CSVs
  - CATS's EuRoC 2021 team data (github.com/catsystems/euroc21-team-data@ef54912c, GPL-3.0)
  - Rocketronics' AltiMAX manuals, already held
  - the private collection's AltiMAX files, counted only

  It found a candidate: STA-CARL2/sta-carl2-altimax/sta-carl2-altimax.xls, a second real AltiMAX Excel export (9,940 rows, GPL-3.0, cache under refs/ only). Its header and events are in German (`ZEIT`, `RAMPE`); an RRC3 and an Eggtimer log of the same flight come with it. Of its five voltage channels, one stays near 0.5 V and one holds about 8.2 V throughout. Two fall from about 7.7 V to about 0.5 V within 0.1 s after the export's own pyro events (24.9 s and 123.1 s). The RRC3 logs its drogue at 23.8 s, the AltiMAX's apogee time, and its main at 121.4 s. That checks the voltages' behavior and their tie to the flight, not a second measurement of the same battery. The private collection has one AltiMAX Excel export.
- [G30](#g30), November 22, 2026, looked at:
  - a web search in German and English for the AltiMAX export's voltage columns
  - GitHub code search for AltiMAX files

  It found nothing new: no maker's statement of the units and no voltage measured another way.
- [G30](#g30), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - web searches for the AltiMAX's Excel export and its voltage columns

  It found nothing new: no .ALS file or AltiMAX export in the listed repositories and no maker page.
- [G31](#g31), October 17, 2026, looked at:
  - GitHub code search for RRC3 exports ("Temperature Events Voltages" extension:csv)
  - CATS's EuRoC 2021 team data (GPL-3.0)
  - RocketPy-Team/RocketPaper (MIT)
  - RocketPy's Juno III data
  - the private collection's RRC3 logs and the other loggers on their flights, counted only

  It found a partial answer: euroc21-team-data@ef54912c's STA-CARL2 RRC3 export states no units. Its altitude is in meters and its pad temperature 36.1. No other logger on that flight records temperature. RocketPaper@23d9271d's real Valetudo RRC3 file states `Temperature [°C]` beside both a feet and a meters altitude column. In the private collection, 90 RRC3 CSVs (copies included), 4 with bracketed units.
- [G31](#g31), October 20, 2026, looked at:
  - public flight-log repositories on GitHub, and airport weather records

  It found two RRC3 exports in feet, one in °C by three other sensors on its flight and one in °F by its airport's air, named in [§4 of the public-logs note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/public-logs-evidence-gaps.md#4-reader-paths-second-flights-and-units-g2-g6-g7-g30-g31). Their voltages fit volts, a weak check.
- [G31](#g31), November 22, 2026, looked at:
  - GitHub exact-phrase code search for the RRC3 export header
  - a web search for the units of mDACS's exported columns
  - GitHub commits since November 19, 2026 with RRC3 terms

  It found an RRC3 primary and backup in osu-bsli/Airbrake-Control-Verification (no license stated: cite only) that match a 2021 TeleMetrum export's peak height and apogee time, so likely one flight. Their Temperature reads closer to the TeleMetrum's as °F than as °C, in a file whose altitude is in feet; the pairing is inferred, not stated. A second RRC3 export, MIT-licensed, in victoria-field7/Student-Project-Soar-NASA-Student-Launch has nothing beside it to check. No statement of units from mDACS itself.
- [G31](#g31), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - a web search for mDACS's export columns

  It found nothing new: no new RRC3 export, and no mDACS page that gives the CSV columns. The RRC3 manual (a third-party mirror) states that altitude, velocity and temperature follow its units setting, as already read.
- [G32](#g32), October 17, 2026, looked at:
  - the public logs the sensor noise note measured at rest (five Blue Raven flights, ten StratoLoggerCF, five AltOS, one RRC3, one team-built board)
  - the makers' datasheets it cites

  It found pad and rest noise for four families, upper bounds that mix in wind and handling, and the datasheets' white noise. It found no family's noise measured over a whole flight, and no hobby receiver's GNSS loop measured against a truth.
- [G32](#g32), November 22, 2026, looked at:
  - GitHub repositories new since November 18, 2026
  - GitHub code search for RRC3 and AltOS exports

  It found nothing for a family without a profile: the new files are Blue Raven and RRC3 exports, both families already profiled.
- [G32](#g32), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)

  It found two more real logs, neither licensed: a TeleMega's (https://github.com/vnemegabriel/CFD-ITBA-ROCKETRY) and a BMP390 flight computer's of a family not profiled (https://github.com/bjornhbengtsson/Mahony-Attitude-Filter-Maiden-Flight). Neither has been scored against the synthetic family.
- [G33](#g33), October 31, 2026, looked at:
  - prs2026/Procyon, a repository new to this search (no license)
  - the private collection, by file hash

  It found one flight on June 7, 2026 with a Blue Raven and a TeleMetrum v4.0 logging barometer and accelerometer, and a Featherweight tracker's GPS beside them. Barometer peaks agree within 3 m (10 ft); GPS peaks read 4% to 5% higher. No radar or optical record. It has no license, so it is cited on the issue and cached under refs/samples-search/G33 only.
- [G33](#g33), November 22, 2026, looked at:
  - GitHub exact-phrase code search for RRC3 and AltOS headers
  - GitHub repositories new since November 18, 2026

  It found two flights with no license stated (cite only), each recorded by a second device on the same rocket: a tracker beside a Blue Raven (dreveron10/Data-compare) and a TeleMetrum beside two RRC3s (osu-bsli/Airbrake-Control-Verification). Neither is a truth from outside the vehicle.
- [G33](#g33), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)
  - AerospaceNU/rocket-flight-data's commits

  It found a partial case: https://github.com/vnemegabriel/CFD-ITBA-ROCKETRY has GPS beside the barometer on one flight, logged by the same computer, no license stated. No ground tracker's record.
- [G34](#g34), October 31, 2026, looked at:
  - prs2026/Procyon, a repository new to this search (no license)
  - Harvard Dataverse, Figshare, Zenodo and arXiv
  - web searches for a hobby rocket's apogee measured by radar or optical tracking

  It found one flight on June 7, 2026 with two barometric loggers and two GPS receivers, each with its own record of the peak and times. It has no license, so it is cited on the issue and cached under refs/samples-search/G33 only. No radar or optical record of a flight.
- [G34](#g34), November 22, 2026, looked at:
  - GitHub exact-phrase code search for RRC3 and AltOS headers
  - GitHub repositories new since November 18, 2026

  It found two flights with no license stated (cite only), each recorded by a second device on the same rocket: a tracker beside a Blue Raven (dreveron10/Data-compare) and a TeleMetrum beside two RRC3s (osu-bsli/Airbrake-Control-Verification). Neither is a truth from outside the vehicle.
- [G34](#g34), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)
  - AerospaceNU/rocket-flight-data's commits

  It found a partial case: https://github.com/vnemegabriel/CFD-ITBA-ROCKETRY has GPS beside the barometer on one flight, logged by the same computer, no license stated. No truth from off the rocket.
- [G35](#g35), November 2, 2026, looked at:
  - AerospaceNU/rocket-flight-data's October 31, 2026 flight, added on November 2 and 3, 2026 (commit c939c32b, GPL-3.0)
  - GitHub code search for `extension:pf2` (250 hits in 31 repositories)
  - rlhatcher/rocketry-files (MIT, commit 2ddcaf88)

  It found a real pair whose clocks differ by about 4,028 s. On the October 31, 2026 flight two of the club's boards count from their own power-on: one logs GPS time beside its clock, the other has no GPS. Liftoff (over 3 g) falls at 5,331.6 s and 1,303.6 s on the two clocks, and each board's peak about 19.7 s after it. It is GPL-3.0 data, so it is cached under refs/samples-search/G35 only, to report statistics and digests. The pairs in the `.pf2` hits and rlhatcher/rocketry-files both start at the boost.
- [G35](#g35), November 22, 2026, looked at:
  - GitHub repositories created since November 18, 2026
  - GitHub commits since November 19, 2026 with Blue Raven terms

  It found dreveron10/Data-compare (created November 21, 2026, no license stated: cite only): a Blue Raven on its own clock and a Featherweight tracker on GPS time, paired in the repository as one flight. Only the tracker has GPS time, and the files don't state that they are the same flight.
- [G35](#g35), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - GitHub code search by extension (.eeprom, .telem, .rff, .xtra, .als, .fipa, .pf2, .odf, .gpx)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - the club repository AerospaceNU/rocket-flight-data's commits since December 4, 2026
  - the repository of the lead found December 4, 2026, by its address

  It found a partial answer: AerospaceNU/rocket-flight-data (GPL-3.0), added December 8, 2026, holds four boards' logs of one K1800 flight on November 21, 2026 whose clocks run from each board's power-on, so liftoff falls at about 14,213, 15,740, 17,448 and 18,299 s on the four, about 4,085 s apart at most, none zeroed at the boost. Each log has a `gpsUnixTimeS` column, but its offset from the board's clock wanders by 85 to 470 s and the receiver has no fix at liftoff (quality 0), so it was not shown to be an independent clock. Cached under refs/ only. The lead found December 4, 2026, tinkerbug/tinkerrocket-flight-log, now answers HTTP 404.
- [G36](#g36), November 2, 2026, looked at:
  - GitHub code search for `extension:pf2` (250 hits in 31 repositories) and `extension:telem` (17 hits, every rocketry repository already named in the project's notes)
  - GitHub code search for CSV files with booster and sustainer words
  - GitHub repositories pushed since October 30, 2026 with rocket words
  - a web search for a two-stage flight's booster log

  It found no log from each stage of one flight. No `.pf2` or telemetry file is named for a booster or sustainer, and the CSV hits are not rocket logs.
- [G36](#g36), November 22, 2026, looked at:
  - GitHub code search pairing booster and sustainer with each logger's header
  - two-stage repositories new since November 18, 2026

  It found nothing new: no staged flight with a log from each stage.
- [G36](#g36), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - the club repository AerospaceNU/rocket-flight-data's commits since December 4, 2026
  - web searches for two-stage reports with logs

  It found nothing that meets the want: the new Carby V4 logs (GPL-3.0) show no staging, and the Cal Poly 2012 two-stage report is still unreadable (the site refuses scripted requests).
- [G37](#g37), November 2, 2026, looked at:
  - GitHub code search for CZML files with rocket words (316 hits) and with apogee or altimeter (none)
  - GitHub code search for glTF binaries of a rocket's flight path (none)

  It found no other program's CZML or glTF of a real rocket flight to set beside a ghost file. The CZML hits are Cesium demos and satellite orbits. A look in Cesium still needs a person.
- [G37](#g37), December 4, 2026, looked at:
  - RocketPy's `data/` commits since November 2, 2026

  It found no new log: RocketPy's `data/` has no commits since November 2, 2026.
- [G38](#g38), November 2, 2026, looked at:
  - NASA Student Launch post-launch reports, by a web search
  - Florida State University Panama City's 2026 post-launch report (no terms stated)
  - Zenodo, Dryad and Hugging Face for rocket flight data

  It found a lead with no log. The Florida State report states the launch-ready vehicle's final mass, its sections' weights, the wind speed and a TeleMetrum's apogee, but publishes no log or motor test. It is cited only, cached under refs/samples-search/G38. The data sites hold no flight log with a weighed mass, a static test or a measured wind.
- [G38](#g38), November 22, 2026, looked at:
  - Harvard Dataverse and Mendeley Data, for rocket flight data
  - the arXiv index, for fits to model-rocket flights
  - a web search of student launch reports with measured mass or wind

  It found nothing new: arXiv 2512.22248 fits eight real flights from apogee alone, with no separately measured mass, impulse or wind.
- [G38](#g38), December 14, 2026, looked at:
  - GitHub repositories created or pushed since December 4, 2026 under rocketry, altimeter, flight-computer, telemetry and simulator words (about 200, every file path listed)
  - Zenodo records published since November 28, 2026 (18 queries)
  - arXiv submissions since November 20, 2026 (12 queries)
  - web searches for a weighed mass, a same-lot static test or a measured wind beside a flight

  It found nothing that completes a row: Sxtvrn/Lynk-V1 (CC BY 4.0 data) gives the rocket's mass as the author's figure with no weighing described, lists the motor's impulse as pending, and has no static test or wind.
- [G39](#g39), November 10, 2026, looked at:
  - RocketPy v1.13.0's example notebooks for the three flights (astra_flight_sim.ipynb, andromeda_flight_sim.ipynb, erebus_flight_sim.ipynb)
  - each flight's folder under RocketPy's data/rockets

  It found no answer. Each notebook imports its log under the name COTS Altimeter Flight and names no make or sensor; Astra's also labels the series Telemetry. The folders hold the log, a drag curve and, for two, a thrust file. The logs are a time and a height (Astra's with a position, Andromeda's with a vertical speed), and none has a header naming a device.
- [G39](#g39), November 22, 2026, looked at:
  - EuRoC 2022's Design, Test and Evaluation Guide (v03, on euroc.pt)
  - the Eggtimer TRS user's guide (version 2.07)
  - RocketPy's notebooks and GitHub, for the three teams

  It found the competition's rule: EuRoC 2022's guide requires single-stage rockets to fly an operational Eggtimer TRS for official altitude logging, its apogee from the TRS's barometric sensor (§3.5, p. 19; no license stated: cite only). That names where the official apogees came from, not what wrote each public log.
- [G39](#g39), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - a web search for EuRoC 2022 team reports

  It found nothing new: no document names the altimeter behind any of the three logs.
- [G40](#g40), October 16, 2026, looked at:
  - NASA TR R-100 (Stoney, 1961), for a tangent ogive among its fineness-3 noses
  - NACA Report 1386 (Perkins, Jorgensen and Sommer) and NACA TN 3716 (Perkins and Jorgensen), for measured pressures on tangent ogives
  - AFATL-TR-77-8 (Butler, Sears and Pallas, 1977)
  - NACA Report 1306, NACA TN 2250 and NACA TN 2399

  It found four NACA and Air Force reports that give a tangent ogive's pressure drag past Mach 1.3, one of them, NACA Report 1386, with a point at Mach 1.24 too; TR R-100 holds no ogive. They are read in docs/research/ogive-wave-drag.md, with the note's own arithmetic to take friction out, and none is committed as data yet.
- [G40](#g40), November 22, 2026, looked at:
  - archive.org's mirror of DTIC reports, by ogive, ogival and nose-shape titles with drag or pressure
  - the CORE and arXiv indexes, for supersonic ogive drag
  - a web search of DTIC and J-STAGE for tangent-ogive pressures at Mach 1.1 to 1.2

  It found nothing new: a Princeton Mach 3 tangent-ogive report (DTIC ADA065131) has its pressure taps on the cylinder only, and AEDC-TR-76-161's forebody drag from Mach 0.6 to 1.4 is of a fighter-shaped body.
- [G40](#g40), December 14, 2026, looked at:
  - NASA NTRS's public API, by title (ogive-cylinder, ogive nose and forebody drag)
  - web searches by exact title for the Strike and Whitfield note and for supersonic tangent-ogive pressures

  It found nothing new that meets the want: NTRS 20040006484 has two Mach numbers, 1.61 and 2.01, so nothing between Mach 1 and 1.3, on one body whose length is 12.2 diameters; NASA TM X-3128, NACA RM L52F23 and NTRS 20030067331 are already cited. Strike and Whitfield's note "Forebody Drag Characteristics of an Ogive Cylinder" (1959), which the references of a report already found (AD0854541) list, is still not located.
- [G41](#g41), November 20, 2026, looked at:
  - NASA TR R-100 (Stoney, 1961) and Hoerner's Fluid-Dynamic Drag (1965), for a subsonic rule for the base behind a boattail
  - NACA RM E54I13 (Salmi) and NACA RM L51L03 (Stoney), for measured base pressures behind cones held without a rear sting

  It found a rule and three measurements. TR R-100 gives the base drag of a conical afterbody as the cylinder's times (r_b/R) cubed on the largest cross-section, and Hoerner's eq. 35 has the same dependence. Salmi's jet-off base pressures behind conical boattails at a 5.6° angle at Mach 0.9 and Stoney's free-flight body from Mach 0.6 to 0.85, read by eye, both put the base drag below that rule, as the Hermes A-3A's flight does. None is a hobby rocket.
- [G41](#g41), November 22, 2026, looked at:
  - archive.org's mirror of DTIC reports, by boattail, base-pressure and strut-support titles
  - a web search for subsonic boattail base drag of model rockets in tunnel tests and theses
  - the TU Delft repository, for rocket base flow

  It found Rubin, MICOM RD-TR-71-17 (1971; DTIC AD0730669; US Government work, approved for public release): a body 63.5 mm (2.5 in) across with an ogive nose and boattails, held on a swept side strut so there is no sting at the base. Its Fig. 17 gives boattail base pressure at Mach 0.7, 0.9, 1.0 and 1.2, jet off included, as plots. A dummy nozzle sits in the base, and it is a tunnel model, not a hobby rocket's flight.
- [G41](#g41), December 14, 2026, looked at:
  - NASA NTRS's public API, by title and report number (afterbody, boattail and base pressure)
  - web searches for RAE TR 66298 and for model-rocket boattail tests

  It found nothing that meets the want: NACA RM L56K22 is still not on NTRS and RAE TR 66298 was not found. NASA TN D-7192 (NTRS 19730015075) is a tunnel test of circular-arc boattails on a jet-exhaust model, not a hobby rocket, and NACA RM L55L21 starts at Mach 0.83.
- [G42](#g42), December 8, 2026, looked at:
  - web searches for barometric apogees set beside satellite apogees on cold and hot days
  - Richard Nakka's page on correcting a barometric apogee for the day's temperature
  - Harvey Mudd College's advanced rocketry course flight-data page, whose table gives each flight's ground temperature

  It found a flyer's page (https://www.nakka-rocketry.net/apogee.html, read December 8, 2026; no license stated, so cite only) that sets a barometric apogee beside a satellite apogee for over forty flights, with ground temperatures from about −25 °C to +30 °C (−13 °F to 86 °F). Its tables are images and it offers no raw files, so no test can read them yet. The course's page (https://pages.hmc.edu/spjut/AdvRoc/FlightData.md.html; no license stated) gives a ground temperature for about forty flights, from 23 °F to 98 °F (−5 °C to 37 °C). Its two flights of July 8, 2017 (ground temperatures 97 °F and 78 °F, 36 °C and 26 °C) and its two of February 5, 2021 (34 °F and 40 °F, 1 °C and 4 °C) each have a barometer's log and a satellite track from the same rocket. The page does not say how each temperature was taken.
- [G43](#g43), January 2, 2027, looked at:
  - the row's issue, for a report of times from an ordinary computer

  It found no report. The row needs a hand test on three computers, which no search can supply.
- [G44](#g44), January 2, 2027, looked at:
  - GitHub repositories pushed since December 14, 2026 under rocketry, altimeter, flight-computer and simulator searches (576 found, 572 file trees read)
  - GitHub code search by file extension, header and column name (37 queries)
  - Zenodo, arXiv, archive.org and Figshare records since December 14, 2026

  It found nothing that meets the want: two public flights have GPS positions (https://github.com/vnemegabriel/CFD-ITBA-ROCKETRY and https://github.com/bjornhbengtsson/Mahony-Attitude-Filter-Maiden-Flight), neither with the liftoff moment and pad position measured apart from the log.

**Real samples.** Each file a real row reads, kept under `refs/`, with its SHA-256 and the test that reads it:

- [G23](#g23): `refs/snapshots/thrustcurve/2026-10-28/search.json`, SHA-256 `6fac854e349521f526c2f8cafadb91b23c91527261380a9461c27a7af892f510`; ThrustCurve.org's answer to a whole-catalog search, recorded unchanged on October 28, 2026 by `validation/oracles/thrustcurve/snapshot.py`; its records used as published facts with ThrustCurve.org's credit; read by `fusionspace-hpr-net`'s test `thrustcurve::each_record_is_the_raw_snapshots_own`.
- [G37](#g37): `refs/rocketpy/data/rockets/NDRT_2020/ndrt_2020_flight_data.csv`, SHA-256 `5e64b446199988ac183b2f3965d76da27e57496bb2a33f78df73aa23fd18d7b8`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/andromeda/flight_data.csv`, SHA-256 `ebd3b757555b564c63937b69d2c222d6596355fc6e938d49537af293a9d48d14`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/juno3/cots_altimeter.csv`, SHA-256 `eef81b3bcc4c285667727c1e2c9ca502a67cb374f5e31bc4f87ed76b8a04c1ee`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv`, SHA-256 `9fe8d17a25e7944267b34a45ed955303afd5818b3f18479a5f7ffb31a574cecf`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/prometheus/2022-06-24-serial-6583-flight-0003-TeleMega.csv`, SHA-256 `befe40714e6b88b3bd5af8cd51b569a94544c486ced299878f66ab264f9105a6`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/EPFL_Bella_Lui/bella_lui_flight_data_filtered.csv`, SHA-256 `ccf8bcecd91d5b912e8f8b3bcf9efe13248453e1a81dc79d2b4daea4e985de2d`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/astg/altimeter_halcyon.csv`, SHA-256 `7f1fec2faa53f63a183c97d8a9b692763e7b53d60eab15cc6f42ab646afa85a0`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/astg/gnss_halcyon.csv`, SHA-256 `1a4715c45c85671c41fd8b3a870a9650548e7e5bae70c781c5e34f054090862f`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/astra/flight_data.csv`, SHA-256 `dd5287b375e84be8961a7c867dc9af764a42752af3109c25086d228978e4acae`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/camoes/flight_data.csv`, SHA-256 `8ceb1a196901569e32a6e9f09067feebb5ca1406d686e402f726e715a1be1dcc`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/camoes/gnss_flight.csv`, SHA-256 `ea6129167650b503477282e6dd2864530145bc33a26487a612dcfc4e781f99e6`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/erebus11/flight_data_filtered.csv`, SHA-256 `045f5b9ed473b80095805d3ca7b831ca4b67c5afbe9156d58d1e91df9fc0b4a9`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/genesis/flight_data_faraday.csv`, SHA-256 `d88a7fc53cbd55d1dafeed5d5c6fcfcad27c7cf8e0a15221e67aae97eaa05a74`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/genesis/gnss_faraday.csv`, SHA-256 `5843d20becfb8cda3246f7ebbca2e090579ffffd5ac148ae3519be91a0c7b90b`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/hedy/cats_tust/filteredDataInfo.csv`, SHA-256 `a5fe9e1a760a17a8c22c920097f3658e00b42030bca7f44123e20d5425fa0d9b`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/hedy/cats_tust/flightInfo.csv`, SHA-256 `481375091cf0da74fd1d933189546d9b846b3ca54b4c29f90d4a90f40b5f7731`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/hedy/cats_tust/gnssInfo.csv`, SHA-256 `8ab7e041385698a4adab7d9abbd3c985c5a38b42ead8667a5b53fc9223cbcbc3`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/juno3/cots_GNSS.csv`, SHA-256 `557c80be4c0d9a5e6a5493177a9adfaa3b02c11b8ff814ed238b53540ac9f062`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/juno3/srad_telemetry.csv`, SHA-256 `8cff1691d9a89bfccdb3a85f1a55ac26432b220c64e1c4c80cd7df16077af39c`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/lince/main_data.csv`, SHA-256 `a9cf47fe2b2e5be03168d36b1c41f0a5651a0c3b6db4ed091e1afc274bd7473e`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/polito/altimeter_cavour.csv`, SHA-256 `f912724676eea0ca9ba031c3779e48f861538814170b050b7bda2887c31f29a8`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.
- [G37](#g37): `refs/rocketpy/data/rockets/valkyrie/flightInfo_merged.csv`, SHA-256 `0c7808a84fb39c83908ba9caa1d2d3ccb609d6db46c3d660b85977e6917795bc`; MIT, RocketPy's repository; read by `fusionspace-hpr-cli`'s test `cli::analyze_writes_a_ghost_of_each_of_rocketpys_logs`.

<!-- evidence: end -->

[register]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/evidence.toml
[label]: https://github.com/nrdptel/fusionspace-eridanus/issues?q=is%3Aissue+label%3Aneeds-sample
[adr]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0278-an-evidence-register-for-every-claim.md
[phrases]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/evidence/pages.rs
[misses]: https://github.com/nrdptel/fusionspace-eridanus/issues/685
