# ADR-491: The flat base is held to its measurements, coasting and under power (2026-12-23)

- **Status:** accepted; closes [#913][i-913] and [#633][i-633]; replaces the flat-base coefficient of [ADR-009][adr-009] and its rule that a burning motor's area comes off the base; withdraws the switch of [ADR-097][adr-097] and the motor areas and pod-set limit of [ADR-092][adr-092] and [ADR-168][adr-168]; keeps [ADR-362][adr-362]'s relief behind a boattail
- **Summary:** HPR Sim's base drag read low below Mach 0.5 and high past it against a full-scale flat base, and lost the motor case's area while a motor burned, which left a tight airframe almost none. It now takes $0.15\,(1-M^2)^{-1/8}$ to Mach 0.82, within 0.003 of that base's four measured points, and joins the old $0.25/M$ at Mach 1.05. While a motor burns, the whole base keeps that drag: tests with a jet near the outside air's pressure, from nozzles to Mach 3.5, put it up to 0.07 off either way from Mach 0.6 to 0.9, and from 0.13 low to 0.12 high from Mach 0.98 to 1.2.

[adr-009]: 0009-subsonic-drag-buildup-surface-finishes-and-drag.md
[adr-030]: 0030-the-afterbody-faster-than-sound-a-boattails-wave.md
[adr-092]: 0092-a-pods-parts-are-barrowmans-once-per-pod-on-the.md
[adr-097]: 0097-a-cause-in-the-drag-sized-by-hpr-flying.md
[adr-144]: 0144-the-2026-10-03-planning-review-leaner-bookkeeping.md
[adr-168]: 0168-pods-powered-flies.md
[adr-362]: 0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md
[fixture]: ../../validation/fixtures/aero/flat-base-pressure.json
[reader]: ../../validation/oracles/naca/flat_base_pressure.py
[hermes]: ../../validation/fixtures/aero/base-drag-under-power.json
[low]: ../research/subsonic-base-drag-low-mach.md
[cyl]: ../research/cylinder-base-drag.md
[power]: ../research/power-on-base-drag.md
[hot]: ../research/hot-jet-subsonic-base.md
[jet]: ../research/transonic-jet-base.md
[edge]: ../research/fin-edge-drag.md
[cavity]: ../research/base-cavity-pressure.md
[log-readings]: ../physics/log-readings.md
[i-68]: https://github.com/nrdptel/fusionspace-eridanus/issues/68
[i-633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[i-667]: https://github.com/nrdptel/fusionspace-eridanus/issues/667
[i-913]: https://github.com/nrdptel/fusionspace-eridanus/issues/913

**Context.** A flat base drags because the air behind it is at a lower pressure than the air around
the rocket. HPR Sim took the coefficient from Fleeman by way of Niskanen's thesis (2009, eq. 3.94):
$0.12 + 0.13\,M^2$ below Mach 1 and $0.25/M$ above, on the base's area. While a motor burned it took
the motor *case's* area off the base first, Niskanen's reading (pp. 50–51). Two things were wrong.

- **Coasting.** NASA TP-2638 (Powers, Huffman and Fox, 1986) measured a closed, full-scale flat base
  held from the side, with nothing behind it. Its Table 4(a) gives 0.153, 0.158, 0.162 and 0.172 at
  Mach 0.30, 0.50, 0.71 and 0.82. The rule gave 0.132, 0.153, 0.186 and 0.207 ([#913][i-913]).
- **Under power.** Tests of a jet leaving a flat base near the outside air's pressure find that, below
  Mach 1, the base drag stays near its value with no jet, on the *whole* base ([the note][power]).
  The jet pulls the pressure down on the ring around it, which about makes up for the area it takes.
  The case rule left a tight airframe a tenth of its base drag. Against the jets below, that is 0.11
  to 0.14 low at Mach 0.9 and 0.21 to 0.30 low at Mach 1.1 ([#633][i-633]).

**Decision.**

1. **Coasting, on the base's area:**

   | Mach number | coefficient |
   |---|---|
   | to 0.82 | $0.15\,(1-M^2)^{-1/8}$ |
   | 0.82 to 0.9 | 0.172, held |
   | 0.9 to 1.05 | a straight line to 0.238 |
   | from 1.05 | $0.25/M$, as before |

   The first row's two constants were chosen on TP-2638's four points, so its fit to them, within
   0.003, is no test of it. It stops at 0.82, the last of them, because it has no top at Mach 1. The
   hold and the line take their shape, not their height, from Hart's finless body in free flight (NACA RM L52E06, 1952), whose base
   drag is level to Mach 0.9, then climbs to a peak of 0.240 at Mach 1.05. So that body is no
   independent test from Mach 0.82 to 1.05.

2. **Under power, the same, on the whole base, at every Mach number.** Neither the case nor the
   nozzle's exit comes off. A drag table with a power-on curve still flies it.

3. **A fin's square trailing edge keeps the old rule** (Niskanen eq. 3.92), under its own name,
   `trailing_edge_drag_coefficient`. Measured edges read 0.10 to 0.19 at low speed and 0.29 to 0.39
   at Mach 0.8 ([fin edges][edge]), so the body's lower value would be further off.

4. **The motor areas leave the interface.** `DragConditions::thrusting` takes no area,
   `with_pod_motors`, `MOTOR_POD_SETS` and `with_full_base_drag_under_power` go, and a rocket with
   motors in more than four pod sets flies. Nothing can take the case off by accident.

**What the measurements show after.** Each error is the rule's value less the measured, on the
base's area ([the readings][fixture], [their reader][reader]). A test pins every range here.

| Measured base, coasting | Mach | before | after |
|---|---|---:|---:|
| TP-2638, on which the rule is fitted | 0.30 to 0.82 | −0.021 to +0.035 | −0.002 to +0.002 |
| Hart's finless body, free flight | 0.7 to 0.95 | +0.028 to +0.071 | +0.007 to +0.027 |
| Hart's body with four fins | 0.7 to 0.95 | +0.067 to +0.102 | +0.046 to +0.053 |
| Cubbage's cylinder (NACA RM L56C21) | 0.6 to 0.9 | +0.049 to +0.086 | +0.033 to +0.043 |
| those three | 1.0 | +0.032 to +0.080 | −0.002 to +0.046 |

| Measured base, a cold jet from it (NACA RM L56C21, Fig. 13(a)) | exit over base | before, case 0.95 of the base | after |
|---|---:|---:|---:|
| Mach 0.9 | 0.25 to 0.75 | −0.136 to −0.108 | +0.014 to +0.042 |
| Mach 1.1 | 0.25 to 0.75 | −0.305 to −0.209 | −0.100 to −0.004 |

Hart's and Cubbage's bases are open: a hollow body, and a nozzle with no flow. Closing Hart's hole
might raise his readings by 0.013 to 0.020, if a closed base read like its rim
([open bases][cavity]). The rule would then read 0.013 low on him at Mach 0.7, 0.003 low at 0.8
and 0.001 to 0.010 high at 0.9 to 0.95.

**Which way it errs.** From Mach 0.6 to 0.95 the rule reads high on every base it wasn't fitted to, so
the drag is too much and the apogee reads low. At Mach 1 it is 0.002 low on one and high on two. Reading high is the flattering side for a waiver's ceiling
([ADR-144][adr-144] §6). It is a smaller error on the same side as before. Under power it moved
*to* that side: the case rule read low there, and gave an apogee too high. The powered base reads up
to 0.07 high to Mach 0.9, 0.12 high to Mach 1.2 and 0.09 high past it, and lower than other jets by
as much or more. The base-drag warnings give both sides ([#68][i-68], [#667][i-667]). More base drag also moves nothing in the
margin or the flutter speed, which don't use it, except through a slower flight.

**Why the whole base, and not the exit's ring.** Scored on 154 readings of a jet from a flat base, as
the root mean square of the error. The jets leave at 0.5 to 1.6 times the outside pressure, with an
exit Mach number to 3.5. Seven of the nine hobby reloads the notes work out sit there near sea level, and
two at 2.4 and 3.9 times it. They come from Cubbage's
curves and from the reports the project's notes cite ([cold jets][power], [near Mach 1][jet],
[hot jets][hot]). Six are firings of solid motors, and the rest are cold. The fixture holds each, with
its page.

| Rule under power | Mach 0.6 to 0.9, 39 readings | Mach 0.98 to 1.2, 49 | Mach 2, exits 0.2 to 0.6 of the base, 9 | Mach 1.6 to 2.4, exits 0.75 and 0.8, 57 |
|---|---:|---:|---:|---:|
| the whole base (this record) | 0.035 | 0.060 | 0.081 | 0.048 |
| the base less the nozzle's exit | 0.061 | 0.128 | 0.101 | 0.038 |
| the base less the case, 0.95 of the base (before) | 0.139 | 0.221 | 0.189 | 0.078 |
| the whole base's own range | −0.071 to +0.067 | −0.130 to +0.114 | −0.122 to −0.023 | +0.003 to +0.086 |

**In this set the ring is nearer in one band: faster than Mach 1.6, around an exit wider than a hobby motor's.**
Hobby exits are 0.19 to 0.68 of a minimum-diameter base, and less of a wider one. Of the 57 readings
there, 54 are one family of nozzles, 0.75 of the base across (Bromm and O'Donnell, NACA RM L54I16).
The ring is the nearer from Mach 1.94 (0.036 against the whole base's 0.045, and 0.014 against 0.050 at 2.41), not at 1.62 (0.053 against 0.049). The 9 at a hobby
motor's size are all from Mach 2 (Reid and Hastings, in MIL-HDBK-762). On those the whole base reads
low and the ring lower still. So this record keeps one rule at every Mach number. The ring would also
need each motor's exit diameter, which most motor files don't hold.

Three more things pull the averages:

- To Mach 0.9, a sonic jet from a wide exit, 0.625 to 0.75 of the base, scores the two alike: 0.046
  for the whole base, 0.045 for the ring. At 0.75 alone the ring is nearer, 0.037 against 0.059. Narrow
  exits and Mach 2 nozzles favor the whole base.
- 43 of the 88 readings to Mach 1.2 are one report's nozzles of Mach 2, 0.75 of the base across, in
  one small tunnel. Without them the order there holds.
- One of the hot report's nozzles was left out, Mach 3.8 through a 35° cone, faster and wider than a hobby
  motor's, and it favors the ring. On its 20 runs at Mach 0.9 in the same range of pressures, the rule would read
  from 0.08 low to 0.15 high, 0.085 against the ring's 0.075. With them the 39 become 59, and the whole base is
  still the nearer, 0.057 against 0.066.

**Also left out,** as other readings in those reports: Henry and Cahn's heated jets; Cubbage's Fig. 10(b), the 5°
jets of Fig. 11(c) again, and his other nozzle angles; Nelson and Scott's at Mach 0.61, 0.77 and 1.29; Scott and Slocumb's below
Mach 0.9 and past 1.2; Bromm and O'Donnell's straight nozzles, and their sonic jets from exits half the base
across (Fig. 3), drawn too small to read well. Those last are a hobby motor's size, and read roughly they favor the
whole base at Mach 1.62, 1.94 and 2.41: at 1.62, five points put it 0.044 off and the ring 0.062.

**Rejected.**

- **Fading to the exit's ring past Mach 1.6,** #633's other option. Cold, the readings of a hobby
  motor's size are nearer the whole base, as above. A hot jet may leave less: on one boattailed body
  at Mach 1.91 it raised the base's pressure coefficient by about 0.08. With that taken off every
  reading, the whole base is still the nearer at a hobby motor's size, 0.031 against the ring's
  0.044. Around the wide exits it is further off, 0.081 against 0.025, and up to 0.12 high. One body
  is too little to rest a second rule on, and the notes hold no hot reading of a flat base this fast.
- **The fitted curve on to Mach 1.** It has no limit there.
- **Taking the fins into account.** Hart's finned base reads 0.03 to 0.04 lower than his finless one
  from Mach 0.7 to 0.9. The two differ in more than fins, so that stays with [#68][i-68].

**Consequences.**

- Every rocket's drag changes, coasting and under power, and so does every flight. The reports are
  flown again in the same change. The guides' Level 1 rocket, 66 mm across on a 38 mm motor, tops
  out at 1,043 m where it read 1,065 m, 2% lower.
- Against the drag curves RocketPy's examples label RASAero's, five of the seven cases at Mach 0.3 are
  within 10%, where two were. Cavour coasting near Mach 0.85 moved the other way, from 13% under its curve to 19%.
  Those are another code's curves with inputs guessed, so they don't choose the rule.
- Against RocketPy flying the drag its examples ship, five of the six apogees come nearer, Calisto's from
  0.60% high to 0.14%. Prometheus 2022's moves away, from 7.3% low to 10.2%: it now peaks at Mach 1.017,
  where RocketPy peaks at 1.048 and HPR Sim did at 1.060. All 102 verdicts stay as they were.
- **Against OpenRocket, which takes $0.12+0.13\,M^2$ on the whole base, most flights now read lower, and agree less well.**
  Below about Mach 0.5 this rule is the higher, by up to 25% at rest. Over the 36 flights of OpenRocket's examples that had no named
  cause, the median apogee goes from 0.18% low to 2.62% low, and the mean size of the gap from 1.00% to 2.57%. Over all 35 private
  flights the median goes from 0.25% to 1.59% low, and the mean size from 2.26% to 2.64%. On OpenRocket's base rule, the whole base
  kept, the two medians are 0.94% and 0.99% low (measured once, not kept): the rest of each move is the coefficient. The two that fly past Mach 1.2 come nearer:
  `C06/1`, which the drag missing under power held 30.13% high, to 0.53% low, and the public `mach-probe` from 4.23% high to 1.20%.
  The tube fin rocket, 6.95% high, comes to 3.78% high.
  Measurements choose the rule here, not this comparison. At the speeds of the slowest flights, Mach 0.08 to 0.19, two bodies held by
  magnets, 31 and 42 mm across and so near a model rocket's size, read 0.142 and 0.147 ([the note][low]), where OpenRocket's
  rule gives 0.121 to 0.125 and this one 0.150 to 0.151. If those bodies are nearer, OpenRocket's apogees read high on such rockets. If its rule
  is, HPR Sim's read low, the flattering side for a waiver.
- **Six more apogees are over 5% low.** Each was flown once more on OpenRocket's base rule, in a copy of the program that
  isn't kept, so these figures were measured once and no test holds them: the difference is what the base coefficient makes.
  - **`Three stage low power rocket [C6-7; C6-0; C6-0]`'s breakdown:** 5.39% low, at Mach 0.38 at most. On OpenRocket's base rule
    it reads 3.98% low, so the coefficient makes 1.41 points of it. Keeping the whole base while a motor burns, as OpenRocket
    does, makes 2.50. The other 1.48 were there before.
    So this flight misses the bar of 5% that the staged examples were held to
    ([ADR-076](0076-a-ork-files-ignitions-and-one-powered-separation.md) §1). The bar stands. The test names this flight as past it,
    and fails if any other joins it.
  - **`C03/1`'s breakdown, `C03/2`'s breakdown and `C03/5`'s breakdown:** one private design, its flights
    either side of Mach 0.8, now 7.43%, 6.49% and 7.12% low. They were 2.00%, 4.09% and 4.72% low before. On OpenRocket's whole drag each is within 0.03%, so the gap is the
    drag. On OpenRocket's base rule alone they read 5.44%, 6.88% and 7.44% low. So the coefficient makes 1.99 points of `C03/1`'s gap,
    and takes 0.39 and 0.32 off the two that pass Mach 0.8, where HPR Sim's is the lower. The rest is not the base's coefficient:
    it is in the other parts of the drag, which the case rule's missing base had partly hidden. `C03/3` and `C03/4`, 7.31% and 6.09%
    low, are the same design, with OpenRocket's parachute open before the top; on that rule they read 4.84% and 3.72% low.
- **One test's bound moves with the drag.** The four tilted-rod probes were held within 1% of OpenRocket's distance from the pad at the top, and
  were at most 0.64% nearer. They now sit 2.06% to 2.48% nearer, since the whole flight is lower and shorter. That
  test is there to catch a rod read the wrong way, not a drag, so its bound keeps its width and is centered on 2.25% nearer. An exact match would now fail it.
- The log reader's bound on burnout changes too. On the new drag a synthetic flight's quiet accelerometer read
  burnout 0.33 s early, past its bound of 0.06 s: its thrust held nearly level as it tailed off, the easing drag
  lifted the trace a little, and the search for the least ended there. The reading stays, and where the trace falls
  as low again, before it is back to half its least, its bound and its 90% interval now run on to that second least
  ([how it is read][log-readings]). Where that wider bound reaches apogee, the top speed's floor stands in for it, or
  no burnout is given where that speed is withheld.
  [ADR-492](0492-burnouts-bound-runs-on-to-where-the-thrust-may-have-ended.md) replaces this rule.
  Reading burnout by the second least was tried and rejected: air brakes that open in the coast make one too.
- Every reading's 90% interval is fitted again on the calibration set, as after any change to the flights. Most ends
  move by 0.02 of the bound or less. Burnout's lies from 0.02 to 0.31 of its bound after the reading, where it lay about it.
  The case rule put its area back on the base as the motor ended, a step in the drag that marked burnout. Without
  the step a smooth tail-off reads early.
- The synthetic flights climb less high, to 4,620 m where the highest reached 4,810 m. So the warning of the barometer's gain
  ([#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752)), which starts at that highest apogee taken down to the 100 m below, now starts at 4,600 m,
  not 4,800 m.
- Between Mach 0.8 and 1, a boattail steep enough to shed its flow drags with the base's own curve for
  the part it sheds. The rest of its drag still runs on a straight line ([ADR-030][adr-030]).
- The Hermes A-3A's boattailed base reads 0.022 to 0.028 high coasting (0.025 to 0.035 before) and
  0.008 to 0.016 high under power, where the case rule left it none and read 0.020 to 0.027 low
  ([the fixture][hermes]).
- [#667][i-667] stays open. No hobby motor's jet has been measured on a hobby rocket's base. Its
  warning is on every flight that burns a motor, in place of #913's.
- The Rust interface changes as decision 4 says. `KnownIssue::BaseDragRule` becomes
  `PoweredBaseDrag`, and `IssueDetail::MotorBurned` goes. `ARCHITECTURE.md` no longer lists a
  nozzle exit area for the base's drag.
- From Mach 1.05 the coasting rule is unchanged, 5% under Love's correlation at Mach 1.5 and 17%
  at Mach 2 ([#68][i-68]).
- **Against real flights it cuts both ways.** With this record, [ADR-490](0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md)
  and [ADR-494](0494-fins-at-large-angles.md) flown together, the 60 private flights read 6.23% high where they read 8.01%, and their
  mean miss falls from 12.10% to 10.92%. The 12 public flights already read low, so they go further off: the mean from 4.61% low to
  5.41%, and the mean miss from 8.83% to 9.37%. OpenRocket's on the same 12 are 6.02% low and 9.26%. Nothing was tuned to either set.
- **Scoreboard:** `accuracy.public.hpr` worse in release 0.3: the measured base drag lowers 12 public flights that already read low, 8.83% to 9.37%.
- **Scoreboard:** `bias.public.hpr` worse in release 0.3: the same flights and the same cause, 4.61% low to 5.41%.
