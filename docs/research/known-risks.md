# Known issues and risks

**What this is.** The project's standing caveats about its models and data, kept by the work
that found them. Each caveat with a GitHub issue is tracked there too; the open ones by priority are under
[issues labeled P-critical](https://github.com/nrdptel/fusionspace-eridanus/issues?q=is%3Aopen+label%3AP-critical)
and [P-high](https://github.com/nrdptel/fusionspace-eridanus/issues?q=is%3Aopen+label%3AP-high). The user-facing
account of each model's accuracy is on the site's model pages and *Accuracy*.

- Two M1.2 sources are pinned from third-party mirrors (MIL-F-8785C, WMO-No. 8). Dryden turbulence
  is an aircraft model, unvalidated for rockets, and no flight uses it (#39). ThrustCurve.org's
  whole solid catalog ships (ADR-288, ADR-301), though the site grants no license for its motor
  records and reserves copyright. 1,084 of its 1,706 curve files carry no license. Records and
  files are used as published facts, the project's own reading, not legal advice (ADR-287,
  ADR-288 §2).
  Motors newer than the snapshot go to M5's cache, whose checks ran on unpinned `refs/samples/`.
  Wall and fin mass may differ from OpenRocket's (M2.2);
- `.CDX1` has no public spec, ERA5 `.nc` may be netCDF4. A new RustSec notice can turn CI red with
  no code change. Barrowman 1966, TIR-33, Galejs, the `.rse` spec and Knacke: never redistribute.
- Aero (M1.5a): slopes are small-angle; fins follow DATCOM's curve through the stall below Mach 1.2
  (ADR-494), body lift Jorgensen's, checked on seven tunnel models and no flight. The Recruiter's six fins miss the printed slope by +3.42%
  (ADR-008). Body lift (Jorgensen, M1.8e6) reads 1–16% high where the crossflow is supersonic. The
  normal force misses the tunnel between Mach 0.8 and 1.2, its CP aft (the flight margin high) at Mach
  0.9 (#1198 warns); fins off, the body reads high from
  Mach 1.5 to 2.96 (M1.8e9's bullet).
- One fin set behind another (#730, ADR-498): each is counted as if it flew alone, so the margin reads high, by 1.0 to 2.0
  calibers on Hagerty's two-stage model at the sourced 5.0 in spacing (1.3 to 2.0 near 0°), and by up to 2.6 on Grigsby's at Mach 1.62. It is given from a low end, the rear set at a low
  share: 0.03 in line, the least of two tunnel tests (Mach 0.03 to 0.09 and 1.62), and 0.30 turned 45°, theory less the most a measured share fell under it. No
  method below Mach 1 is ready, the flight stays on the sum, and tube fins count by analogy.
- A blunt tip's cap (M1.8e7) is checked only on a sphere-cone (#101); a boattail past 16° is worth
  0.67 to 1.35 calibers of doubt.
- A marched flare (M1.8e18) reads +51.5% and +50.4% at Mach 3.95 and 4.63; a near-flat flare leaves
  the crossing's pole: +0.129% on the tests' rocket, as much as +4.34% on the two short-shouldered
  bodies (#108).
- A shape the march has no rule for costs its own share, not the body's (ADR-489). Unmeasured: a step
  (#87: up to 0.09 cal too far aft per mm on a 54 mm rocket, 0.35 with half-size fins), a lip out of
  its wake (#120: 0.11 and 0.32 a mm of rise, lips to 300 mm), a flare not conical (#2127), a blunt nose steeper than
  24° to its base (#121: to 0.8 and 2 cal aft of slender-body theory's), a tube behind a boattail
  (#681: to 0.77 cal aft of first-order theory's). A pointed tip past its start reads its body's
  moment 18% low to 16% high on eight runs, like for like, minus flattering (#121, #2139).
- `.ork` (M3.1): `hpr sim` flies 116 of 170 configurations offline after one fetch, 161 with
  `--accept-design-errors` (M4.5j's report; 20 need the flag since #1273 checks shoulders); powered splits, several in turn (ADR-160), unpowered
  before apogee when the part keeping the nose opens a device by the split (ADR-165); recovery flown as OR
  flies it (ADR-153), `hpr sim` too (ADR-159, dropped stages' descents unvalidated, #179);
  parallel stages only on one axial stage (ADR-171); a fin on a nose cone flies with its root along the surface (ADR-166), its
  supersonic tip cone approximate there; tube fins fly, drag likely low (#228); screw heads read
  simpler, warned;
- `polished` 2 µm may be 0.5 µm in a newer OR (ADR-061). Pods (ADR-092) fly without pod–body
  interference, a single pod's moments dropped (#213).
- Drag: against RASAero II's Calisto hpr reads −14.9% to −5.1% supersonic (ADR-030); against
  MIL-HDBK-762 the body reads 6–10% low past Mach 1.6 and high through Mach 1 (#67, #68); against
  the Arcas Robin it reads high at every row (#70, #72, #73). A flat base reads up to 0.054 high from
  Mach 0.6 to 0.95 and, with a jet, from 0.13 low to 0.12 high from Mach 0.98 to 2.4 (ADR-491); no hobby base is measured.
- In wind, a slow rocket's drift rests on body lift: Juno III's apogee drift is 332 m in hpr, 321 to
  281 m over Galejs's `K` 1.0 to 1.5 (oracle corrections, #1196).
- Flight: tip-off is flown by default for a design with two or more rail guides at different stations (M1.14b15;
  `--no-tip-off` turns it off). RocketPy's phase, code to code with no flight, moves landing points by up to
  3.765% of the apogee, farther from the pad in 23 of 26 flights (ADR-357): turned off, a landing point errs nearer
  the pad, the flattering side for a landing area. The phase is held to RocketPy's on RocketPy's normal force and in still air;
  its crosswind turn on hpr's own normal force, which a default flight in a crosswind flies, is up to 4.733 deg/s from
  RocketPy's, with no independent reference in the validation set (ADR-358, #1538, M1.14b12). No turbulence. A thrust line, a
  CG or a fin a little off is flown only where given (`hpr mc`'s four scatters, `Asymmetries`; ADR-497): left out, the
  spread of landings reads small, the flattering side, and no hobby size is measured. A drawn CG off its axis is the
  design's own (#219, #2134); large angles checked in tunnels only (a fall with no recovery glides tail-first, #241; its ascent peaks
  unshown, #243); two apogees on a near-flat rail (#242).
  Recovery omits canopy overshoot, opening-load factor, added mass and airframe drag (the fall reads fast, the
  drift short: `hpr sim` notes it where little is open, #1252, and warns under any device but a tumble, #756);
  attitude freezes at deployment, streamer pleats unmodeled (+58% on Kidwell's; #1165 warns), tumble reads +19%
  and long tubes, past its fit's 2.3 to 2.8 diameters, fall slower than flown. A canopy flies one drag
  coefficient at every speed (#741 warns). A streamer past its correlation's fit, and a motor's curve flown as
  measured at every air pressure, warn (#1264, M10.2b24), and `hpr mc` counts each over its flights; so does a nozzle's test stand taken to be at sea level, which no file records (#2073).
- An RRC3's pad (ADR-463): placed by the 300 ft arming altitude it ships with. One set to arm lower starts its file nearer the pad, and
  its apogee then reads high by up to the pad's error, which the bound holds. Its liftoff and flight time are withheld.
  A surge of pressure in the file's first rows, on one set to arm under 300 ft, can put the pad outside its error.
  Nothing places the pad of its raw `.rff` download yet: pressures with no zero, so every height of one is withheld.
- Log readings (M7.2b, ADR-281): bounds held only on the six synthetic logger profiles; a spike
  rising no faster than a coast (16.42 m in its last second at 20 Hz) reads as the top; some `disturbed_top` withholdings are true tops (#762); no
  reading rests on one or two of a log's first three samples, two taken to be bad at most (ADR-473); no reading from GNSS.
  [M7.2c, the rest of the readings](../decisions-and-roadmap.md#m7-2c)
  ([ADR-283](../decisions/0283-the-rest-of-the-readings.md), its rules): no tuning flight's top
  reaches its own part's range (0.492 of it at most), so clipping is held on a ±8 g log of the
  500 Hz IMU flights (28 of 38 reach it) and a high-g part's by unit tests alone; the main's
  opening bound leaves out a canopy's filling time
  ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779), the opening's bound); a fall
  under no canopy reads as one canopy's
  ([#780](https://github.com/nrdptel/fusionspace-eridanus/issues/780), no canopy told from one);
  the coast witness assumes under 0.25 g of drag in the last second before apogee; an
  accelerometer whose pad, coast and thrust don't settle which way up it reads, or that shows no
  thrust, gives no top acceleration (`direction_unstated`); an AltOS file's `acceleration` is
  told from a barometer-only board's estimate by its columns alone, so a TeleGPS's would be read.
- Reports pinned to six decimals or 1e-7 relative; no oracle runs in CI.
- Export: State's Category IV rewrite (RIN 1400-AE73, interim final rule listed for 2026-09) may
  redefine the hobby-rocket exclusion; re-read it when published (`export-control.md`, ADR-192).
