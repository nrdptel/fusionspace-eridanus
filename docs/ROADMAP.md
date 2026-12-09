# Roadmap

Open work only; done work is [archived](roadmap-done.md) unchanged by `cargo xtask records`.

**Rules:**

- **The queue sets the order.** The current milestone is the queue's first open, unblocked entry,
  else the first such entry in file order; an entry whose open increments are all blocked is
  blocked. Open `P-critical` issues come first (ADR-144 §4).
- A milestone is done only when every *done when* bullet is shown by a command's output and CI is
  green on every platform it runs; then check its box, take it off the queue and run
  `cargo xtask records`, which archives it.
- A milestone too big to ship at once is split in place into increments (`a`, `b`, `c`…), each with
  its own *done when*; a blocked one is marked `[blocked]`, with the reason.
- New milestones may be added (at the right position, with a *done when*). Existing *done when*
  bullets may be tightened but never loosened without an ADR. Milestones are never removed,
  renumbered or moved later in the order without an ADR, and an archived entry is never edited.
- A `Loft lessons:` line lists ids from `docs/research/loft-lessons.md`; a milestone owning one
  (first on its row) ships its named tests, which `cargo test -p xtask` checks once it is done.
- Budgets (`cargo test -p xtask`): this file 56,000 bytes, a line 120 characters, an entry 40
  lines.

## Queue

The order of work after the `P-critical` issues (ADR-144 §2, ADR-162, ADR-163, ADR-322, ADR-377): lines
`N. M<id> title`, ids open in this file (`cargo test -p xtask` checks).

1. M10.2 Release 0.2: the flight analyzer
2. M0.13 Awareness and care on the sites
3. M1.14 Accuracy inside the envelope
4. M2.3c2 Logged traces
5. M2.12 Descent rates against the logs
6. M2.13 Landing points against the tracked landings
7. M2.14 Speed off the rail against the accelerometer logs
8. M2.15 Drag in the coast against the logs
9. M2.16 The next flight from the last one's log
10. M2.17 Time to apogee against the logs
11. M2.18 The top speed against the logs
12. M2.19 The pitch wavelength against the gyro logs
13. M2.20 The fast flights' top speed against the accelerometer logs
14. M2.3d4 A stage's override that adds to its parts
15. M2.3c9 Every flight OpenRocket flies
16. M7.3 A flight against its simulation
17. M2.3c3 OpenRocket's newest release
18. M2.6 An open benchmark
19. M7.4 Fault diagnosis
20. M10.3 Release 0.3: accuracy and diagnosis
21. M2.11 Fin flutter held to measurement
22. M2.3c7 Faster than sound: published flights
23. M6.3 Challenge specs and presets
24. M6.4 Airbrakes
25. M6.2e Robust mode
26. M6.6 Submission packs
27. M6.7 Ejection charges
28. M3.5 RASAero `.CDX1` import/export
29. M3.6 RocketPy interop
30. M2.9 The other tools' cells
31. M6.8 Field kit: checklists, the settings check and the ground-test log
32. M0.7b Rocketry explained: recovery, wind and motors
33. M10.4 Release 0.4: the competition kit
34. M4.4 C ABI and WASM
35. M9.0 UI architecture ADR plus a spike
36. M9.2 3D flight replay with a ghost
37. M10.5 Release 0.5: the app preview
38. M0.7c Rocketry explained: live figures
39. M5.6a A catalog of hpr's own: format, search and a parts list
40. M8.2 Edit model for UIs
41. M9.1 Desktop app shell
42. M5.6b Parachutes and recovery hardware
43. M8.1 Design assistant
44. M5.6c Motor hardware and rail buttons
45. M5.6d More makers and electronics
46. M3.4 RockSim `.rkt` import/export
47. M9.3 Web PWA
48. M10.6 Release 1.0: the app
49. M0.7d Rocketry explained: the rest of the hobby
50. M11.1 A motor of your own
51. M11.2 Experimental solids
52. M12.1 Parachute gores
53. M12.2 Opening loads
54. M9.4 Mobile
55. M9.6 The four web tools, rebuilt
56. M6.5 Roll control: tail-fin tabs and canards
57. M13.3 Flight computer logic
58. M13.1 Ground station

## Phase 0: Foundations

- [ ] **M0.7 Rocketry explained** (ADR-195; VISION V49, V50). Guides to
  high-power rocketry on the docs site, illustrated, then live ([research](research/guides.md)).
  Each opens with its scope, reader and how far to trust it; words before equations; a worked
  example a CI-run program prints; one idea per figure, in the drawing language, made from hpr's
  output by a command CI reruns; uncertainty as a band, its flattering side marked. No verdicts;
  copyrighted and share-alike sources only cited; exam questions never answered.
  - [ ] **M0.7b Recovery, wind and motors** (recovery as one timeline, weathercocking and rail
    exit, thrust curves and delays), after M6.8. *Done when:* as M0.7a; charges only as M6.7's
    ranges, "ground test first" ahead of them.
  - [ ] **M0.7c Live figures,** after release 0.5, on the app's plotting code. *Done when:* inputs
    in the text redraw each figure through `hpr-wasm`, offline, with the CLI's numbers (a test
    each); outside a model's range it grays out with the reason; scripts off keeps the static
    figure; M0.7a's two clipping checks run on the drawn figures at each input's least, default
    and largest value; its acceptance pass, in its PR, redraws each figure (ADR-282).
  - [ ] **M0.7d The rest of the hobby,** after 1.0: certification, safety codes and waivers,
    construction, wiring, staging and air starts, linking out more than writing. *Done when:* as
    M0.7a; rule pages carry a source date, a stale-after date CI fails past, and "not legal
    advice".

- [ ] **M0.8 Product guides** (ADR-196; VISION V51). Each product gets a
  landing page and an illustrated tour ending on a public real flight, in M0.7's format and checks
  ([research](research/product-guides.md)). No picture is taken by hand: CLI output as terminal
  figures from `xtask cli --check`'s runs, plots from hpr, app screens from end-to-end tests at
  fixed device sizes, labels in captions; phone and watch captures also fail on crossing the
  device's safe area. From 0.2 on, each release's checklist needs its guide (Phase 8).
- [ ] **M0.9 One name, one design** (ADR-205). Every surface says FusionSpace
  HPR as ADR-199 §1 has it, and follows the pinned design system rule by rule, each checked.
- [ ] **M0.13 Awareness and care on the sites** (ADR-275; VISION V53). A thin
  banner and a footer line that change through the year (heritage and awareness months, health,
  access, science and space days, rocketry safety), from a dated, sourced table
  ([calendar](research/awareness-calendar.md), [practice](research/awareness-practice.md)).
  - [ ] **M0.13a The banner, the footer line and the help page.** *Done when:* the pattern is in
    the product system first; the docs site and fusionspace.co show at most one banner and one
    footer line, picked in the reader's browser by ADR-275's rule, with no location lookup and
    nothing with scripts off; a test fails a row with no organizer's page, past its stale-after
    date, an unparsed window or a banner over 90 characters; the page check, on a date in each
    month, fails a clipped, overlapping or unlabeled banner at every width in both themes; a help
    page lists checked crisis lines with their date; its acceptance pass is in its PR (ADR-282).
  - [ ] **M0.13b Beyond the banner.** *Done when:* a code of conduct with a way to reach the
    maintainer, a page on getting involved (youth programs, clubs, mentoring, each linked to its
    organizer), and an issue template for a barrier to access are in the repository and linked from
    the site's landing page.
## Phase 1: Physics core (the heart), with validation interleaved

- **M1.8** is done; its entry: [archive](roadmap-done.md#phase-1-physics-core-the-heart-with-validation-interleaved).
  - **M1.8e** is done; its entry: [archive](roadmap-done.md#phase-1-physics-core-the-heart-with-validation-interleaved).
    - [ ] [blocked] **M1.8e16 The blunt tip's handover, past 24°** (the rest of the old e13,
      ADR-044). Deferred above Mach 4 with #108 (ADR-143); the vertical tip's error goes to M1.14d
      below Mach 2.5, M1.14h above. *Done when:* the vertical-tip switch is gone or measured again,
      fixtures and the guide moving together; and, ahead of that, issue #108 closed: a rule for the
      loading through a crossing whose answer settles as the nose is cut finer, on a body that
      crosses (the committed nose under a 30° cap at Mach 4.63), and that leaves TN 3527's printed
      ogives where they are.
- [ ] **M2.3 Real flights.** Split a to c (ADR-081); its bullets met by M2.3b, open for
  M2.3c (ADR-083).
  - Cases from the RocketPy flight data with their ERA5 environments, which needs a weather-file
    reader: a netCDF reader or a documented conversion.
  - Also the corpus flights that have logs.
  - Loft lessons: L83.
  *Done when:* at least 6 real flights are in the report, with apogee error and altitude-trace
  RMS; mean absolute apogee error is reported against the 5% target; each outlier has an
  explanation.
  - [ ] **M2.3c Corpus flights with logs.** The private designs that have a flight log,
    in their day's weather; *done when* each is in a report as anonymized statistics beside
    M2.3b's. `hpr-sim-fixtures` has 89 in its tier A, with their days' weather (ADR-151). Split
    (ADR-163):
    - [ ] **M2.3c2 Logged traces.** *Done when:* each M2.3c1 flight whose log M7.1 reads has its
      altitude-trace RMS from liftoff to apogee, aligned at liftoff, in that report.
    - [ ] **M2.3c3 OpenRocket's newest release** (ADR-212). *Done when:* the fixture and public
      OpenRocket reports fly its newest release after 24.12 beside 24.12 on the flights both
      fly, each named, and its steps to a first answer are recounted (ADR-241). Moves: accuracy.
    - [ ] **M2.3c9 Every flight OpenRocket flies** (ADR-311). *Done when:* the scoreboard has
      a row `coverage.collection`, higher better, reading each simulator's flights flown out of the
      `.ork` flights of tier A from the fixture report's own fields (HPR Sim 68, OpenRocket 24.12 79
      of 83 today), and `scoreboard --check` fails if HPR Sim's cell falls; HPR Sim flies every flight
      OpenRocket 24.12 flies, or each one left is counted by cause in the report's *Not flown* table
      beside an open issue and an ADR with the measurement saying why; a flight flown here for the
      first time has its mass and CG compared in the report with OpenRocket's own read-back for that
      configuration, counted, before it joins an average; #358,
      #359, #360, #361, #181 and #362 are closed or carry that ADR.
    - [ ] **M2.3c7 Faster than sound: published flights** (ADR-236). *Done when:* the
      real-flights report scores every COTS-motor flight on RASAero II's published comparison
      list whose design ships with RASAero II, read by hpr's own `.CDX1` importer, each not read
      or not flown counted by cause; errors split at Mach 1, 2.5 and 3.5 (the list's measured
      Mach where given), the count within 0.1 of each cut, at least 5 scored past Mach 1 or an ADR
      shows fewer exist; beside RASAero II's published errors, reconstructions flagged. The
      fixture report splits at Mach 1 too.
      Moves: accuracy above Mach 1.
- [ ] **M2.3d4 A stage's override that adds to its parts** (ADR-335; ADR-336: in four; ADR-342:
  a queue line of its own; met when M2.3d8 and M2.3d9 are). *Done when:* an `.ork` stage whose
  mass or center override doesn't cover its parts is flown as OpenRocket 24.12 weighs it, its
  mass, center and inertia held to OpenRocket's on probe designs but for two lower-stage probes'
  inertia across the axis (a pinned gap, ADR-342 decision 3), and is no longer held back.
  - [ ] **M2.3d8 The stages an added mass is still refused on** (ADR-341: in five; met when
    M2.3d11 to M2.3d14 are). *Done when:* ADR-336 decision 1's for M2.3d8.
    - [ ] **M2.3d11 The stage a parallel stage hangs on, weighed with it** (#1429). *Done when:*
      ADR-341 decision 2's for M2.3d11.
    - [ ] **M2.3d12 An added mass on parts that weigh nothing** (#1430). *Done when:* ADR-341
      decision 2's for M2.3d12.
    - [ ] **M2.3d13 Flights that move, release or part** (#1431). *Done when:* ADR-341 decision
      2's for M2.3d13.
    - [ ] **M2.3d14 The rocket's inertia beside a parallel stage's covering override** (#1432;
      after M2.3d9). *Done when:* ADR-341 decision 2's for M2.3d14.
  - [ ] **M2.3d9 The inertia with a motor aboard** (ADR-336; ADR-342; #1424). *Done when:*
    ADR-342 decision 3's for M2.3d9.
- [ ] **M2.6 An open benchmark** (ADR-209 §9). *Done when:* public cases with design, log and
  weather, each file's license recorded; a runner scores any simulator's predictions file the same
  way; HPR Sim's and OpenRocket's scores on a docs page from a committed report. Moves: accuracy.
- [ ] **M2.9 The other tools' cells** (ADR-240, ADR-246), after M3.6. *Done when:* the scoreboard's
  RocketPy cells for accuracy, bias and round trips, OpenRocket's and RocketPy's past Mach 1 and for
  the 50% and 90% ranges, and each tool's time for one flight on one reference machine are read from
  committed reports, or name a capability the tool lacks, checked in its current docs with the
  date; RocketPy's steps to a first answer are recounted (ADR-241); and each filled cell names the
  release it was read from and every defect open in that tool's tracker that its own report says
  moves apogee by more than 0.5%, with that size (unsized ones marked), flown with the fix too
  where the fix is public and its license allows (ADR-246). Moves: none of HPR Sim's numbers; it
  fills the columns they are compared with.
- [ ] **M2.12 Descent rates against the logs** (ADR-338, in two; met when they are). Moves:
  accuracy, on a second output.
  - [ ] **M2.12a The rule and the predictions.** *Done when:* ADR-338 decision 1's for M2.12a.
  - [ ] **M2.12b The errors.** *Done when:* ADR-338 decision 1's for M2.12b.
- [ ] **M2.13 Landing points against the tracked landings** (ADR-347, in two; met when they
  are). Moves: accuracy, on a third output.
  - [ ] **M2.13a The rule, the readings and the predictions.** *Done when:* ADR-347 decision 1's
    for M2.13a.
  - [ ] **M2.13b The errors.** *Done when:* ADR-347 decision 1's for M2.13b.
- [ ] **M2.14 Speed off the rail against the accelerometer logs** (ADR-352, in two; met when
  they are). Moves: accuracy, on a fourth output.
  - [ ] **M2.14a The rule, the readings and the predictions.** *Done when:* ADR-352 decision 1's
    for M2.14a.
  - [ ] **M2.14b The errors.** *Done when:* ADR-352 decision 1's for M2.14b.
- [ ] **M2.15 Drag in the coast against the logs** (ADR-360, in two; met when they are).
  - [ ] **M2.15a The rule, the readings and the predictions.** *Done when:* ADR-360 decision 1's
    for M2.15a.
  - [ ] **M2.15b The errors.** *Done when:* ADR-360 decision 1's for M2.15b.
- [ ] **M2.16 The next flight from the last one's log** (ADR-370, in two; met when they are).
  - [ ] **M2.16a The synthetic check, the fits and the predictions.** *Done when:* ADR-370 decision 1's
    for M2.16a.
  - [ ] **M2.16b The errors.** *Done when:* ADR-370 decision 1's for M2.16b.
- [ ] **M2.17 Time to apogee against the logs** (ADR-380, in two; met when they are). Moves: new
  rows `accuracy.time-to-apogee` and `bias.time-to-apogee`.
  - [ ] **M2.17a The rule, the reading and the predictions.** *Done when:* ADR-380 decision 1's
    for M2.17a.
  - [ ] **M2.17b The errors.** *Done when:* ADR-380 decision 1's for M2.17b.
- [ ] **M2.18 The top speed against the logs** (ADR-388, in two; met when they are). Moves: new
  rows `accuracy.top-speed` and `bias.top-speed`.
  - [ ] **M2.18a The rule and the predictions.** *Done when:* ADR-388 decision 1's for M2.18a.
  - [ ] **M2.18b The errors.** *Done when:* ADR-388 decision 1's for M2.18b.
- [ ] **M2.19 The pitch wavelength against the gyro logs** (ADR-398, in two; met when they are).
  Moves: new rows `accuracy.pitch-wavelength` and `bias.pitch-wavelength`.
  - [ ] **M2.19a The reading, its check and the predictions.** *Done when:* ADR-398 decision
    1's for M2.19a.
  - [ ] **M2.19b The errors.** *Done when:* ADR-398 decision 1's for M2.19b.
- [ ] **M2.20 The fast flights' top speed against the accelerometer logs** (ADR-401, in two; met
  when they are). Moves: `accuracy.top-speed` and `bias.top-speed`, the flights past 227.7 m/s
  counted apart.
  - [ ] **M2.20a The reading, its check and the predictions.** *Done when:* ADR-401 decision 1's
    for M2.20a.
  - [ ] **M2.20b The errors.** *Done when:* ADR-401 decision 1's for M2.20b.
- [ ] **M2.11 Fin flutter held to measurement** (ADR-279). *Done when:* HPR Sim's flutter readings
  are scored against at least three distinct fins measured fluttering (wind tunnel or flight, none
  of the wings Martin's line was drawn through; repeat runs of one design are one fin) from
  published tests by at least two research groups, each fin committed with its table and page:
  planform, thickness, mounting (clamped root or glued to a tube), material and the shear modulus
  used (the effective value, and a ply's where given), and the test's air pressure, temperature and
  Mach number, each marked measured or assumed; for each fin, `validation/reports/latest.md` gives
  the flutter speed's error against its lowest measured onset (the test's speed step stated), with
  its sign under each modulus reading, and the side of Martin's line the figure 3 check places it
  on (a fluttered fin placed on the safe side is a flattering error); the flutter page states the
  largest flattering-side error, or that the cases show none, with the range of Mach number and
  thickness ratio they cover and that they are not a bound, and either one case lies inside
  Martin's thickness ratios (1–10%) or that gap stays open in evidence row G22; a test pins each
  case's error and side, and a mutation probe that multiplies the speed by √2 fails one; the same
  fins and the calculator's own examples are compared with Bennett's BSD-licensed calculator, each
  within 1% or the difference put down to a named modeling choice that a test pins; G22's kind and
  what it leaves unchecked are updated from these; and the scoreboard gains a flutter row, HPR
  Sim's largest flattering-side error over the cases with their count, each other tool's cell read
  from its current docs with the date or named as a capability it lacks. Fewer than three fins or
  one group only by an ADR that gives the count found and why no more are published, the gap left
  in the report.
- [ ] **M1.14 Accuracy inside the envelope** (ADR-143 §6, ADR-220). The core band (Mach 0–2.5)
  first, then the extended band in M1.14h; angle of attack ≤ 15°, high angles M1.14e's. *Done
  when:* real flights meet the 5% mean apogee target, hpr is at least as accurate as OpenRocket on
  the same real flights, and on the private collection's flights all three fly its mean absolute
  apogee error is below OpenRocket 24.12's and its newest release's (ADR-212), its mean bias
  within 3%; and M1.8's Cd bullet is met or its gap re-measured in an ADR.
  - [ ] **M1.14b References, Mach 1.5–2.5.** *Done when:* each in ADR-143 §6b reported or refused.
    Met when its ten increments are (ADR-351's decision 2 and ADR-357's decision 4 give each
    *done when*; ADR-358 splits M1.14b9, ADR-363 M1.14b10, ADR-373 M1.14b7).
    - [ ] **M1.14b9 The tip-off pivot, held to RocketPy's** (ADR-358: in two; met when
      M1.14b11 and M1.14b12 are). *Done when:* ADR-357 decision 4's for M1.14b9.
      - [ ] **M1.14b12 The crosswind tip-off on HPR Sim's own normal force** (after M1.14e,
        #1538). *Done when:* ADR-358 decision 1's for M1.14b12.
  - [ ] **M1.14c Transonic, Mach 0.8–1.2.** *Done when:* the stop rule ends it, gaps re-measured,
    the Basic Finner's row at Mach 1.08 (#619) among them.
  - [ ] **M1.14d Supersonic, Mach 1.2–2.5.** First the switches that fall back to slender-body
    theory and overstate stability (#87, #120, #121, the vertical tip), then drag (#222) and M1.8e's
    body-alone misses. *Done when:* as M1.14c, with M1.8's Cd bullet met or re-measured, and the
    Basic Finner's rows from Mach 1.29 to 2.38 (#619, #1502) re-measured.
  - [ ] **M1.14e Large angle of attack.** *Done when:* its cost measured; past 1%, a model built.
  - [ ] **M1.14f Audit's physics gaps.** *Done when:* each cited and tested, or measured negligible.
  - [ ] **M1.14g Figures.** *Done when:* accuracy and aero pages show CI-checked plots with errors.
  - [ ] **M1.14h Extended band, Mach 2.5–3.5,** after the core-band increments (ADR-143 §6h).
    *Done when:* each fixed or re-measured in an ADR: the four switches' errors at Mach 3 (CP aft,
    flattering); #108's Mach 2.90–2.95 step (sign not yet measured); M1.8e's Mach 2.96 body-alone
    row (+16.9% in the body-alone C_Nα; conservative on the finned rocket, CP forward); the Basic
    Finner's two rows above Mach 2.5 (#1502; slope low, CP forward).
## Phase 2: Library surfaces and interop

- [ ] **M5.6 A catalog of hpr's own** (ADR-197; VISION V52). Commercial parts
  beyond OpenRocket's catalog, which stays the base ([research](research/parts-catalog.md)).
  Every value carries its source, the date read and whether it was stated, measured or derived.
  Facts only: no vendor text or photos; vendors' published dimensions and masses are used with
  credit and no vendor is asked (ADR-305).
  - [ ] **M5.6a Format, search and a parts list,** after release 0.5. *Done when:* the reader
    refuses a value with no source or date (a test each); `hpr parts search` and `show` (and
    Python) find parts in both catalogs by maker, by number and by a description's words (a test
    each); a design's parts list names each catalog part by maker, number and quantity, with a
    link where the catalog has one, and lists the rest as custom with sizes; an imported `.ork`'s
    list names the parts its `<preset>` tags name.
  - [ ] **M5.6b Parachutes and recovery hardware,** before M8.1. *Done when:* each Cd is stored with
    its reference area, and one with none doesn't size a chute; a range's ends are compared on one
    area (Knacke's projected-to-nominal ratio, its type or a named nearest); descent and landing
    energy take the low C_D·S end, drift and opening load the high, a test and a mutation probe
    each; five or more parachutes from each of three makers.
  - [ ] **M5.6c Motor hardware and rail buttons.** *Done when:* a catalog case, retainer and buttons
    move mass and CG to hand-computed values; a catalog case or closure beside a motor file is
    refused by name unless that motor's mass is marked as excluding hardware (a test each path).
  - [ ] **M5.6d More makers and electronics.** *Done when:* a mass range states what it spans; a
    family's spread takes the part's mass from its geometry; a unit's tolerance draws uniformly in
    Monte Carlo, CG and inertia with it; the margin and descent rate report its worst end, a test
    pinning the direction.
## Phase 3: Uncertainty, optimization, challenges

- [ ] **M6.2 Optimization engine.**
  - Continuous and discrete design variables, including motor choice and catalog parts.
  - Constraints and single- or multi-objective goals.
  - Algorithms: CMA-ES, NSGA-II, Bayesian/EGO; robust (MC-in-the-loop) mode.
  *Done when:* benchmark functions converge to known optima within tolerance; a "hit 3,048 m"
  design problem is solved with the result validated by re-simulation. Split a to e (ADR-138).
  - [ ] **M6.2e Robust mode.** *Done when:* a Monte Carlo statistic is optimized with common random
    numbers, the winner checked by a fresh Monte Carlo run.
- [ ] **M6.3 Challenge specs and presets.**
  - A TOML/JSON challenge format: target apogee and scoring, impulse limits, stability
    min/max, rail-exit velocity, mass/length/diameter limits, budget (including live motor
    prices), in-stock-only, drift and landing limits, descent-rate and landing kinetic-energy
    limits, payload.
  - Presets (each cited, dated, and flagged "verify against current rules"): Spaceport America
    Cup/IREC-style, NASA Student Launch-style, TARC-style, and a generic target apogee.

  *Done when:* each preset is solved end to end from both the CLI and Python, with a Pareto report
  and a check that the winners satisfy every constraint by re-simulation; and the Student Launch
  preset meets ADR-246 §1: the 2027 handbook's 14 College/University limits by requirement number
  at both ballasts, the four winds, a closed-form second method, and a test and a mutation probe
  for the side each check errs.
- [ ] **M6.4 Airbrakes** (VISION V16).
  - Deployable drag surfaces: added drag as a function of deployment and Mach, from a table or a
    cited semi-empirical estimate; deployment rate limits.
  - A controller interface: a user's controller, sampled at a fixed rate, reads simulated sensors
    (seeded noise) and commands deployment. A reference apogee-targeting controller ships.
  - Drag only (ADR-193): every flap follows the one deployment command, with no pitch or yaw
    channel; a single flap out is a fault, not a command. The brakes stay retracted until burnout
    and retract on an abort, a power loss or an attitude more than 30° from the launch elevation
    (IREC §7.3.1, §7.4).

  *Done when:*
  - RocketPy's air-brakes example, flown with the same drag table and controller, matches RocketPy
    within 3% in apogee and in the deployment history.
  - A challenge spec (M6.3) can target an apogee using airbrakes.
  - The design check reports the stability margin with the brakes retracted and fully deployed,
    from rail exit to apogee, and warns when either falls below zero or below a minimum the user or
    a challenge spec sets (IREC's stable-when-inert rule; ADR-192); a test flags a design stable
    only with the brakes out.
  - With one flap stuck out, the check reports the trim angle of attack along the flight, from
    the flap's drag acting off the axis; a test and a mutation probe pin that it errs high.
  - Tests show the brakes stay retracted through boost and retract on each abort condition.
- [ ] **M6.5 Roll control: tail-fin tabs and canards** (VISION V16, V45;
  ADR-193; [research](research/roll-and-drag-control.md)).
  - Roll only: M6.4's interface gains one roll command, which a fixed mixer turns into equal and
    opposite deflections; no pitch or yaw channel. A stuck surface is a fault, not a command.
  - Tabs first: a hinged trailing-edge tab on a tail fin turns the fin like a cant of τ·δ over the
    span it covers, τ from Glauert's thin-airfoil flap effectiveness below Mach 0.7 and linear
    theory (τ = c_f/c) above Mach 1.25, with M1.8's roll damping. Mach 0.7–1.25, where tabs can
    reverse (RM L8E25) and buzz (RM L53I29), is warned as unvalidated. A tab whose rotation
    stiffness is unknown or below c·ω/V = 2.0 (NASA/TP-2006-212490) is warned of buzz.
  - Then canards: fixed canards with their downwash on the aft fins (NACA Report 1307); when
    deflected for roll, a warning where the tail's exposed span exceeds 0.75 of the canards'.
  - Design checks: stable with every surface neutral and with any one stuck at its limit (the trim
    angle reported); a stuck surface's steady roll rate against the pitch natural frequency (roll
    lock-in); neutral through boost and on an abort, a power loss or an attitude more than 30° from
    the launch elevation (IREC §7.3.1, §7.4).
  - Steering to a target point, and pitch or yaw control, are out of scope (ADR-193).

  *Done when:*
  - The subsonic tab effectiveness reproduces Glauert's closed form at c_f/c = 0.1, 0.2 and 0.3
    to 1e-12, and the error against NASA TP-1353's tail-fin ailerons (Mach 1.6–2.96, Figure 18
    digitized by pixel) is published with its sign.
  - The canard–tail interference term's error against a public canard–tail wind-tunnel case (TP-2157
    or TM X-3070, picked in the milestone's ADR before running) is published with its sign, and a
    test fails with the term removed; the canard warning is silent at a span ratio of 0.75 and
    fires at 0.76.
  - A roll-rate hold flown on tabs follows the linearized closed-loop response to a step roll
    disturbance within 2% of the step at every sample.
  - Each check above has a test. The margin check (neutral and stuck), the stuck-surface trim, the
    lock-in check, the canard warning and both edges of the buzz band each have a test and a
    mutation probe pinning that they err toward warning.
- [ ] **M6.6 Submission packs** (ADR-163; VISION V29). *Done when:* from the CLI and Python, a
  public example design yields Student Launch's numbers (each section's landing kinetic energy,
  descent time, drift at 0, 5, 10, 15 and 20 mph) and IREC's prediction table (rail-exit speed,
  thrust to weight, least static margin, largest acceleration and speed, flutter speed, apogee),
  each matched by an independent hand calculation; each number checked against a limit comes
  from its unflattering side, pinned by a test and a mutation probe: kinetic energy from low C_D
  and high mass, descent time and drift from high C_D and the apogee bound's top, drift from
  apogee over the pad; flutter speed from a cited model inside its range, with top speed from the
  low-drag end; a declared apogee carries a two-sided 95%/95% Wilks bound, n printed, failed runs
  counted, the measured model error beside it; a ballast solver re-checks the margin and refuses
  a target it can't reach.
- [ ] **M6.7 Ejection charges** (ADR-163; VISION V25). *Done when:* the black
  powder mass for a bay's gross volume and a target gauge pressure, or the shear pins' load at the
  high end of their strength, follows a cited sizing with an efficiency factor from published
  ground tests; it errs high against that measured basis (a test and a mutation probe), prints the
  bulkhead load at the sized pressure, and says "ground test first". Fetter's 2025 measurements
  join that basis (ADR-194), each rule with a test and a mutation probe: a packed bay is sized to
  separate, never from the empty-bay pressure, and his TR-1 and VTS-1 fixtures as packed get at
  least 1.4 times (a margin) the charges that first separated them cleanly (1.0 g, 1.6 g); the bulkhead
  load is his model scaled to his largest shot (36.6 psi, 23.75 predicted, 0.5 g in 150.8 in³);
  at the deployment's highest simulated altitude, a packed charge grows by the packed peak's fall
  (3.58 to 0.9 psi), linear in ambient pressure between his 14.7 and 3.3 psia shots, the
  bulkhead load never falls, and above 20,000 ft no black-powder size is printed, sealed
  canisters or CO₂ named instead.
- [ ] **M6.8 Field kit: checklists, the settings check and the ground-test log** (ADR-194;
  VISION V46–V48). Library, CLI and print
  ([field tools](research/suite-field-tools.md)).
  - A launch checklist and guide built from the design: steps chosen by recovery type,
    altimeters, tracker, staging and charge type, grouped in Student Launch's ten procedure
    areas, safety steps marked; rule-ordered steps cite their rule, and moving one warns.
  - The settings check: main altitudes, apogee delays, Mach lockouts, backup offsets and the motor
    delay, typed in or read from a documented source, against the Monte Carlo flight: ranges and
    the side each errs, no verdict.
  - The ground-test log: Fetter's columns and five-step outcome scale, in a schema'd file, keyed
    by bay and packing. M6.7 shows its spread, and never suggests a charge at or below a logged
    failure, nor under 1.4 times the smallest separation logged (Fetter's 40% margin).

  *Done when:*
  - On public examples (dual deploy with two altimeters and a tracker; two-stage), the checklist
    keeps Tripoli USC 7-8, 13-8 and 13-9's order (a test each, mutation-probed by a swap); a
    motor-ejection design gets no altimeter steps; each cited rule shows its source date, a
    stale-after date and "not legal advice" (a test each).
  - Each edge in [the note's settings table](research/suite-field-tools.md#the-settings-check) is
    checked against the Monte Carlo flight's one-sided 95%/95% Wilks bound on that side (at
    least 59 runs; runs and failed runs printed), and the backup rule against its rule, each
    firing just past its edge and silent just inside (a test and a mutation probe each).
  - A ground-test log round-trips through its schema; a property test and a mutation probe pin
    the log's two floors.
  - The docs site has a launch-day guide built from the same steps, and the example's printed
    checklist is snapshot-tested.
## Phase 4: More formats and embeddings

- [ ] **M3.4 RockSim `.rkt` import/export** (clean room, from the RockSim XML doc and samples).
  - Loft lessons: L69, L70, L71.
  *Done when:* the corpus `.rkt` files import, and the exports reopen in our importer with
  semantic equality.
- [ ] **M3.5 RASAero `.CDX1` import/export** (from samples only). Fix the Loft `<Location>` bug
  class.
  - Loft lessons: L72, L73, L74.
  - Loft lessons: L98, L99.
  *Done when:* the corpus `.CDX1` files import with overall length within 0.5% of the stated
  values.
- [ ] **M3.6 RocketPy interop.** Export a runnable RocketPy script and `.rpy`; import `.rpy` where
  feasible.

  *Done when:* exported corpus designs run in RocketPy (oracle venv) and agree with hpr within the
  M2.1 tolerances.
- [ ] **M4.4 C ABI and WASM.** `hpr-ffi` with a cbindgen header and a C example built in CI;
  `hpr-wasm` package with generated TS types and a Node test.

  *Done when:* the C example and the Node test run in CI and reproduce a reference flight.
## Phase 5: Flight data and forensics

Log readings need no design file or simulator (ADR-046): `hpr-flightdata` may not depend on
`hpr-sim`; the synthetic flights, M7.3 and M7.4 are in `hpr-forensics`. Formats, methods and the
log corpus came from Debrief.
- [ ] **M7.3 A flight against its simulation.** Sim-versus-real residuals, then fitting Cd scale,
  mass, motor impulse scale and wind to a log (Levenberg–Marquardt plus a Bayesian option with
  uncertainty).

  *Done when* (all of ADR-257 §1–4): residuals are reported for a real flight against its
  simulation; each fitted parameter's 90% interval, least squares and Bayesian, passes M7.2's
  test; a committed report gives the 7 public logged flights' fits, the collection's as
  aggregates, and apogee predicted from the log cut at burnout beside the forward simulation's
  (`accuracy.from-boost`);
  one `hpr` command draws predicted and logged altitude and velocity, liftoff to landing, under
  launch-day conditions. A reading keeps the provenance M7.2 gave it wherever it meets a simulated
  number. Split a to g (ADR-314, ADR-377).
  - [ ] **M7.3c The Bayesian option** (ADR-317: in two, below; met when they are). *Done when:* the same
    parameters, by a Bayesian fit with uncertainty, pass the same test, truths drawn from the stated ranges and
    not its prior.
    - [ ] **M7.3c2 The Bayesian fit under the test** (ADR-320: in two, below; met when they are). *Done when:*
      `hpr_forensics::fit` has a Bayesian option,
      the posterior of the least-squares fit's unknowns sampled by M7.3c1 around its answer, flying each draw;
      `cargo xtask fit` writes its counts beside the least-squares fit's, on the same 1,000 fitted flights of
      each of sets A and B and the same 1,500 flights for the wind (1,497 with a track read), truths drawn
      from the stated ranges and not its prior; its raw 90% credible intervals pass ADR-257 §1's three counts
      on sets A and B, counted per design, its three probes failing; the drag and impulse scales are
      identified on set A, and every parameter comes back not identified on pure noise; its effective and
      failed draws are counted; the fit's page says what it adds and how far to trust it.
      - [ ] **M7.3c4 The Bayesian intervals pass** (ADR-321: in three, below; met when they are). *Done when:*
        the Bayesian option's raw 90% credible intervals pass ADR-257 §1's three counts on sets A and B,
        counted per design, its three probes failing,
        on the same flights, truths drawn from the stated ranges and not its prior; `fit --check` fails when
        one doesn't; the drag and impulse scales stay identified on set A and every parameter not identified
        on pure noise; the fit's page says how far to trust it.
        - [ ] **M7.3c6 The drag on heights alone.** *Done when:* set A's drag scale's raw 90% credible
          intervals pass ADR-257 §1's three counts on the same 1,000 flights, counted per design, their probes
          failing, and no Bayesian count that passed before it fails; whatever the posterior states of the
          wind's shear on heights alone is stated with its source, not fitted.
        - [ ] **M7.3c7 Every count.** *Done when:* M7.3c4's *done when*, whole.
  - [ ] **M7.3g The least-squares intervals pass again** (#1108, ADR-377; in three, ADR-384; met
    when M7.3g3 is). *Result (ADR-385):* ended under ADR-384 decision 5, not met; off the queue.
    - [ ] [blocked] **M7.3g3 The intervals pass again** (ended, not met, ADR-385: a third rule,
      or a new test, needs a record). *Done when:* with M7.3g2's rule in force, every
      least-squares row on sets A and B of `validation/reports/fit-intervals.md` reads *passes*,
      the check enforced in `cargo xtask fit`; set B's drag scale leaves `KNOWN_GAPS`; ADR-257's
      narrowed, widened and shifted probes still fail; an ADR amends ADR-368; the pages that state
      the caveat follow the regenerated report. If the rule splits the shares into classes, each
      class passes too.
- [ ] **M7.4 Fault diagnosis.**
  - A hypothesis library with simulate-able fault models: motor under/over-performance, CATO or
    early burnout, high drag or damage, weathercocking, marginal stability/coning,
    early/late/no drogue, main failure, separation → ballistic, baro-port or ejection pressure
    artifacts, Mach baro error, fin flutter or fin loss, delay mismatch, airstart failure.
  - Rank the hypotheses by evidence; explain in plain language; suggest the data that would
    disambiguate.

  *Done when:*
  - A seeded synthetic benchmark with at least 200 faulty flights reaches top-1 accuracy ≥80%
    and top-3 ≥95%, reported.
  - At least 2 real anomalous flights are analyzed (if the data exists; otherwise note it).
## Phase 6: Design experience (library level)

- [ ] **M8.1 Design assistant.**
  - Templates: minimum diameter, 3FNC, dual deploy L1/L2/L3.
  - Automatic checks (stability window, motor fit, rail buttons, flutter margin, recovery sizing).
  - Auto-size parachutes to a target descent rate, at the range's fast end (ADR-197).
  - Suggestions with reasons.
  - Loft lessons: L97.
  *Done when:* every template simulates and passes its own checks, and each check has
  positive/negative tests.
- [ ] **M8.2 Edit model for UIs.** A command/undo model over the design tree, stable ids, change
  events, and cheap incremental re-simulation hooks.

  *Done when:* property tests show undo/redo is a round trip, and re-simulation after an edit is
  measured.
- [ ] **M8.3 CAD interop** (ADR-144 §9; VISION V33). Files only: FreeCAD and its Rocket Workbench
  are copyleft and never read. *Done when:* a part exported to FreeCAD and re-imported keeps its
  mass properties within a stated tolerance, and an imported fin or nose flies the same aero as its
  native equivalent.
  - [ ] **M8.3a Mesh export** (STL, 3MF, OBJ). *Done when:* any part, watertight, in millimeters.
  - [ ] **M8.3b Drawings** (SVG, DXF, PDF). *Done when:* fins, rings, nose profiles, tube cut lists.
  - [ ] **M8.3c FreeCAD script.** *Done when:* it rebuilds the design as a parametric feature tree.
  - [ ] **M8.3d STEP export.** *Done when:* B-rep solids through a permissively licensed kernel.
  - [ ] **M8.3e Mesh import.** *Done when:* exact mass properties; aero recognized, or flagged.
  - [ ] **M8.3f STEP import.** *Done when:* a permissive B-rep reader, or Neer's licensing call.
  - [ ] **M8.3g Printed parts** (ADR-191). *Done when:* a part exported for
    printing names its material's heat-deflection temperature at ISO 75's 1.80 MPa load from a
    cited datasheet; a fin printed upright, so that bending pulls its layers apart, warns; a
    printed fin's flutter speed takes a measured or cited shear modulus, says it is unvalidated,
    and has a test and a mutation probe pinning that it errs low.
## Phase 7: UI, 3D, web, mobile (after release 0.4, ADR-162)

- [ ] **M9.0 UI architecture ADR plus a spike.** Compare the leading option (web UI plus WASM core,
  PWA, Tauri v2 for desktop and mobile) against all-Rust. Build a throwaway 3D trajectory spike in
  each and measure bundle size, frame rate on a phone-class device profile, and development effort.
  `desktop.md`'s default, Tauri 2, is replaced only for a measured reason (ADR-164 §5). The ADR
  also names which part of the mobile app would own a watch link (ADR-191), and the app's winning
  axes from its survey, with `.ork` round trips that lose nothing (ADR-209 §11–12). It also sets the
  app's license, with its reasons; the leading option is `FSL-1.1-ALv2` (ADR-315).
  - Loft lessons: P15 (read the UI notes in Loft's maintainer notes before the spike).
  *Done when:* the ADR is merged with measurements.
- [ ] **M9.1 Desktop app shell.** Design editor (2D profile plus 3D model), simulation runner,
  plots, file import/export. Inspired by the workflows of OpenRocket, RASAero and RockSim, but
  modern; a part picker over the catalog and a parts list to buy from (ADR-197). Its clicks and
  typed entries to a first answer fill the scoreboard's steps rows (ADR-241).
- [ ] **M9.2 3D flight replay with a ghost.** Real vs simulated flight on terrain, wind
  visualization, time scrubber, chase/ground/onboard cameras.
- [ ] **M9.3 Web PWA.** Fully client-side, offline, installable; the same UI.
- [ ] **M9.4 Mobile.** Offline PWA first, then Tauri mobile iOS/Android; a touch-first "pad day"
  mode: the day's forecast, the best launch hour, drift on the field and a flight card (ADR-163).
  Its done-when includes its guide (ADR-196): a capture fails when an element's box leaves the
  device's safe area, from each platform's published insets and corner radii, with a test that
  moves a label into a corner and fails; a later watch milestone takes the same check.

(The M9.1–M9.4 *done when* criteria are written in M9.0; M9.2's include release 0.5's shell
that opens a design or a log, flies and plots it, ADR-163; each includes the product system's
checklists for its platform, ADR-164.)
- [ ] **M9.5 Accounts and cloud saves** (VISION V20).
  - Optional accounts that save designs and flights and sync them across devices. Everything still
    works signed out and offline; accounts only add sync and sharing.
  - A saved flight stores its inputs and seed and is re-flown on open, so storage stays small.
  - Neer will pay for hosting if the project takes off. Choosing and signing up for a provider is
    his call, put to him when this milestone starts.

  *Done when:*
  - An ADR is merged comparing hosted and self-hostable options, with monthly costs at 100, 1,000
    and 10,000 users.
  - Sign-in, save, sync and delete-my-data are tested end to end, and edits made offline merge on
    reconnect without loss (a property test).

- [ ] **M9.6 The four web tools, rebuilt** (ADR-191; VISION V42). Charge, Window
  and Muster move into the library and the app; Motor Finder's pages become the app's motor picker,
  and its scraper stays a hosted service ([research](research/suite-web-tools.md)). No old site is
  turned off before its replacement ships; turning one off is Neer's.

  *Done when:*
  - every workflow in the research note's table runs in the app offline, live stock and weather
    falling back to their caches; those marked *service* run through the hosted Motor Finder;
  - density altitude, METAR ceilings, NWS alerts and a calm-window search are library functions,
    each pinned by tests against a cited formula or a recorded response; drift is pad day's
    simulated landing;
  - Muster's compatibility graph is a sourced data module whose validator fails on each kind of
    bad edge (a test each), and a design check names the reloads that fit a case;
  - Charge's backup file imports with its logs intact, and each old site's URLs have a tested map
    into the app;
  - its acceptance pass, in its PR, reaches each screen (ADR-282).
- [ ] **M9.7 Field equipment and frequencies** (ADR-194; VISION V47). A register
  of altimeters, trackers, radios, cameras, payloads and batteries, a settings snapshot with each
  flight, a pad-hold battery budget and a club frequency board across vendors; offline, shared
  between phones by file or QR code.

  *Done when:*
  - the board flags two devices on the same or overlapping channels within and across vendors'
    documented channel tables (each table sourced), and is silent on adjacent clear channels (a
    test each, and a mutation probe on the overlap rule); its license notes carry a source date,
    a stale-after date and "not legal advice";
  - the battery budget uses each device's pad-state draw and errs short (a test and a mutation
    probe);
  - a flight's settings snapshot feeds M6.8's settings check and its M7.1 record;
  - its acceptance pass runs under launch conditions: no network, two phones in emulators sharing
    by file and by QR code read through an emulated camera, and the battery budget run to the end
    of its longest stated pad hold; its recording is on the PR (ADR-282).

## Phase 8: Releases (ADR-162)

Each release is met when ADR-162 §2's checklist holds at a commit on `main` and its release steps
are written in [`docs/releasing.md`](releasing.md); publishing and tags stay Neer's. From 0.2
on, the checklist also needs the release's product guide, written by the release milestone in
M0.8a's form and passed by a cold read (ADR-196, ADR-282): 0.2 the analyzer's; 0.3 updates the
simulator's and the analyzer's; 0.4 the competition and field kits'; 0.5 and 1.0 the app's. Each
guide has a *Compared with* section: named tools, measured comparisons from a report, the gaps,
and at least one capability none of them has, checked against its docs with the date (ADR-209). No release
waits on outside users: each from 0.2 on has an emulated flyers' pass instead, three flyers with
three personas and two or three planted defects, void if it catches none (ADR-377 §3).

- [ ] **M10.2 Release 0.2: the flight analyzer** (ADR-395; met when both are). *Done when:* the
  checklist holds after M7.1, M7.2, M7.3a, M7.3b, M7.3d, M7.3e, M7.3f, M7.3g (met, or ended with its
  gap recorded: ADR-385), M2.8 and M0.9g (M7.3c is 0.3's, ADR-377); each archive's smoke test reads
  a log with no design file; and a fit or residual of a flight that meets a condition on ADR-163
  §4's list carries its warning.
  - [ ] **M10.2b The release** (ADR-412: in eight; met when they are). *Done when:* M10.2's, whole.
    - [ ] **M10.2b3 The warnings the sort asks for** (ADR-414: in ten). *Done when:* ADR-412's.
      - [ ] **M10.2b10 The smoother, fit and comparison** *Done when:* ADR-414's.
      - [ ] **M10.2b11 The height track's readings** *Done when:* ADR-414's.
      - [ ] **M10.2b12 Accelerometer, synthetic logs, evidence** *Done when:* ADR-414's.
      - [ ] **M10.2b13 Subsonic drag** *Done when:* ADR-414's.
      - [ ] **M10.2b14 Fast drag** *Done when:* ADR-414's.
      - [ ] **M10.2b15 Stability** *Done when:* ADR-414's.
      - [ ] **M10.2b16 Recovery and flutter** *Done when:* ADR-414's.
      - [ ] **M10.2b17 Design files and masses** *Done when:* ADR-414's.
      - [ ] **M10.2b18 Weather, wind and launch** *Done when:* ADR-414's.
    - [ ] **M10.2b4 The analyzer's survey, landing page and tour** *Done when:* ADR-412's.
    - [ ] **M10.2b5 Python in the tour and its comparison section** *Done when:* ADR-412's.
    - [ ] **M10.2b6 Version, changelog, install pages, README's top** *Done when:* ADR-412's.
    - [ ] **M10.2b7 The emulated flyers' pass** *Done when:* ADR-412's.
    - [ ] **M10.2b8 The checklist** *Done when:* ADR-412's: M10.2's, whole.
- [ ] **M10.3 Release 0.3: accuracy and diagnosis.** *Done when:* the checklist holds after M2.3c2,
  M7.3, M7.4, M7.5; with M2.7, M2.8 and M2.6 met; M1.14b to M1.14g and M1.14i each met or ended by ADR-143's stop
  rule with its gaps in an ADR; and on the held-out flights all fly, HPR Sim's mean absolute error
  is below 24.12's and that of any OpenRocket release out before M2.7 is met (M2.3c3, ADR-212; a
  paired bootstrap interval reported, resampled by flight and by design, ADR-279), its absolute bias
  within 3%, and its 50% and 90% ranges each hold the logs within their bounds; only if M1.14 ended
  by the stop rule short of these may an ADR record the miss instead (ADR-209 §7).
- [ ] **M10.4 Release 0.4: the competition kit.** *Done when:* the checklist holds after M6.3,
  M6.4, M6.2e, M6.6, M6.7, M6.8, M3.5 and M3.6.
- [ ] **M10.5 Release 0.5: the app preview.** *Done when:* the checklist holds after M4.4, M9.0
  and M9.2; the app opens a design or a log, flies, plots and replays it in 3D with the ghost, on
  the desktop and the web; its acceptance pass and recording are in its PR (ADR-282); and at least
  twelve emulated flyers (six personas, each played by two reviewers, going on while either of the
  last two meets a new problem) have done its tasks with eight to ten defects planted; a report
  gives each task's successes, the median and range of its times, the problems by how many met
  them, and the defects caught with a 95% Clopper–Pearson interval (ADR-377 §4).
- [ ] **M10.6 Release 1.0: the app.** *Done when:* the checklist holds after M10.5, M5.6a, M8.2,
  M9.1, M5.6b, M8.1, M5.6c, M5.6d, M3.4 and M9.3, and its acceptance pass and recording are in its
  PR (ADR-282).
## Phase 9: The suite's new lines, one at a time after 1.0 (ADR-162 §4, ADR-163 §5)

Neer's, 2026-10-04. Research: [propulsion](research/suite-propulsion.md),
[parachutes](research/suite-parachutes.md), [avionics](research/suite-avionics.md),
[the hardware line](research/suite-hardware-line.md). ADR-162 §6's
guardrails bind each line, and each ships its product guide with its first milestone (ADR-196).

Motor designer (VISION V36, V37):

- [ ] **M11.1 A motor of your own.** *Done when:* a user's `.eng` or `.rse` flies labeled
  uncertified, and a motor's mass can sit in parts at their own positions (tested on a
  draining tank's center of gravity against its closed form).
- [ ] **M11.2 Experimental solids.** Grain regression (BATES first), r = a Pⁿ, Kn, nozzle
  losses; the design flies on its nominal ballistics. *Done when:* a constant-Kn case matches its
  closed form to 1e-9; BATES designs match openMotor run headless within bounds written before
  the run; the maximum expected operating pressure (high burn rate, hot grain, start-up peak)
  errs high and the case burst margin low, each with a test and a mutation probe; the error
  against Nakka's static tests is reported.
- [ ] **M11.3 Certified hybrids.** *Done when:* a Contrail hybrid flies with oxidizer and grain
  apart, and agrees with RocketPy's hybrid motor on the same inputs within bounds written before
  the run.
- [ ] **M11.4 Nitrous blowdown.** *Done when:* an equilibrium tank, its injector's C_d A fitted
  as AIAA 2013-4045 fits it, reproduces that paper's equilibrium-model error on its ground test by
  the paper's integrated measure, within a bound written before the run.
- [ ] **M11.5 Hybrid and liquid design,** after Neer's export-control call. *Done when:* a CEA
  port reproduces RP-1311's sample problems to their printed digits.

Recovery designer (VISION V38):

- [ ] **M12.1 Parachute gores.** Flat, hemispherical and semi-ellipsoidal canopies to 1:1 SVG and DXF.
  *Done when:* each gore construction is named with its source; a gore set's sewn area equals a
  separately computed area of the surface it builds to 1e-6; in the MIT DXF generator's
  construction (overlap zero), hemispherical outlines match it within 0.5 mm; descent bounds
  bracket two vendors' tables, reference areas pinned.
- [ ] **M12.2 Opening loads.** Knacke's method, from the high end of C_D S. *Done when:* the load
  errs high against a measured opening load from a public report (a test and a mutation probe),
  the snatch force at line stretch is modeled or named a validity limit, and it prints "drop test
  first".

Avionics (VISION V39):

- [ ] **M13.1 Ground station.** Its packets include a compact event and position message that a
  watch can decode (ADR-191). *Done when:* a packet codec round-trips bit-exact under
  proptest, fuzzing finds no panic, and a simulated flight's packets replay as an M7.1 record.
- [ ] **M13.2 GPS tracker logic** (`no_std`). *Done when:* it builds for an embedded target,
  survives a dropout from the receiver's modeled speed and acceleration limits, and its radio
  schedule meets FCC §15.247's channel, dwell and power rules.
- [ ] **M13.3 Flight computer logic** (`no_std`, no heap). *Done when:* a fault-injection Monte
  Carlo over Mach 0–2.5, its run count fixed in an ADR before it runs, counts premature and
  missed deployments and failed runs; each rate's 95% Clopper–Pearson upper bound meets a target
  written in that ADR; each lockout's test is mutation-probed.
- [ ] **M13.4 Avionics hardware,** with Neer. *Done when:* Neer has built and bench-tested a board, ERC
  and DRC pass in CI, and it has flown beside a commercial primary.
- [ ] **M13.5 More boards** (ADR-191). Trackers and flight computers in several
  sizes and radios on one firmware ([hardware line](research/suite-hardware-line.md)). *Done when:*
  a second board runs the M13.2 or M13.3 firmware with only its board-support module changed,
  and Neer has built and bench-tested it.
- [ ] **M13.6 Control hardware** (ADR-193; held tier, ADR-192): drag-only airbrakes and roll-only
  tabs (roll canards later, if M6.5 shows they keep their roll), each function on one actuator
  through a common linkage where the design allows. Firmware and hardware are not written for
  the project, and never kept on GitHub or in a third-party cloud service, until a ruling or a
  lawyer's answer puts them outside the Munitions List. *Done when:* that answer is recorded; Neer
  has bench-tested neutral on power loss and on each abort condition; and a flight on 5 kN·s or
  less lands inside the 95% Monte Carlo band of M6.4 or M6.5's simulation for apogee and the roll
  rate's history.
- [ ] **M13.7 Ground-test bench** (ADR-194, ADR-291; public tier: it flies nothing and moves no control
  surface). A pressure logger for a sealed chamber and a wired firing box under the product
  system's ground-test rules, both writing M6.8's ground-test log. *Done when:* Neer has built and
  bench-tested both; the logger reads within its transducer's rated accuracy of a reference gauge
  across its range, with a rise time of 2 ms or less, its sample rate and port damping recorded;
  seven 0.5 g FFFFg shots (by volume, as Fetter's) in an empty 150.8 in³ chamber give a mean peak
  from 23.68 to 33.85 psi (28.76 ± 5.08, about 28.8 ± 5.1, from the seven peaks Fetter's Fig. 7-5
  lists and their sample deviation, 4.36 psi, with t = 2.179: a correct logger with Fetter's scatter
  lands inside about 93% of the time), the band fixed so a logger's own scatter can't widen it and
  the shots' sample deviation recorded; the figure's printed 28.49 and 4.04 don't match its own
  peaks (4.04 is their population deviation); or the gap is recorded in an ADR with the measurement;
  with a fresh battery and shorted leads, the continuity test stays below the named e-match's rated
  test current (0.04 A for MJG's Firewire); and each interlock blocks firing in a test.
