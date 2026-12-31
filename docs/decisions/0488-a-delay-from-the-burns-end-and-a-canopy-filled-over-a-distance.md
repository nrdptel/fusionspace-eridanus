# ADR-488: A motor's delay from its burn's end, a canopy filled over a distance, and what the descent and delay lines say (2026-12-22)

- **Status:** accepted; closes [#1811][i1811], [#1813][i1813] and [#1830][i1830] by fixes, [#1870][i1870], whose fix pull request #2168 merged, and [#741][i741], whose error stays with its warning; amends [ADR-012][adr-012]; changes no tolerance and no validation reference
- **Summary:** A motor's ejection delay now starts where NFPA 1125 starts it, where the thrust falls to 5% of its peak, not at the thrust curve's last point: a median 0.067 s sooner over 924 motors, 3.65 s on AeroTech's plugged L400W, and at most 2.64 s on a motor sold with a delay. A canopy on Knacke's fill constant is full after a distance through the air, or after his time, whichever comes first, so one that opens at rest at apogee fills. `hpr sim`'s delay line calls its band a tolerance for certification firings. The recovery page says which way one canopy drag coefficient errs. Release 0.2.0's list of known gaps stays, and names what is fixed since

[i741]: https://github.com/nrdptel/fusionspace-eridanus/issues/741
[i1811]: https://github.com/nrdptel/fusionspace-eridanus/issues/1811
[i1813]: https://github.com/nrdptel/fusionspace-eridanus/issues/1813
[i1830]: https://github.com/nrdptel/fusionspace-eridanus/issues/1830
[i1870]: https://github.com/nrdptel/fusionspace-eridanus/issues/1870
[i367]: https://github.com/nrdptel/fusionspace-eridanus/issues/367
[adr-012]: 0012-recovery-drag-areas-triggers-inflation-and-the.md
[adr-451]: 0451-m10-2b8-the-checklist.md
[clock]: ../research/delay-clock-start.md
[clauses]: ../research/nfpa-1125-2026-timing-clauses.md
[flown]: ../research/delay-offset-in-flight-logs.md
[tmt]: ../research/tmt-delay-study-2018.md
[small]: ../research/small-canopy-speed-cd.md
[recovery]: ../physics/recovery.md
[motor]: ../physics/motor.md
[pick]: ../pick-a-motor.md
[record]: ../research/flattering-side-sort.toml

**Context.** Releases 0.2.0 to 0.2.3 warn of each of these. The physics and the words behind the warnings are still to fix:

- **#1811.** Knacke's filling law is a distance: "parachutes should open within a fixed distance", $s_f = n D_p$
  (NWC TP 6575, 1991, printed page 5-42). His time form, $t_f = n D_0/v$ (page 5-43), follows only while the
  speed holds. HPR Sim fixed $t_f$ from the airspeed at deployment. Moving level at 1 m/s, that gave a 1.5 m
  (4.9 ft) canopy 12 s to fill. The rocket fell 216 m (709 ft), reaching 29.3 m/s (96 ft/s) on the way.
  [ADR-012][adr-012] patched the end point alone: at zero airspeed the canopy opened at once.
- **#1813.** A delay ran from the thrust curve's last point. NFPA 1125 §7.8.4 starts it "at the point where
  thrust falls below 5 percent of peak thrust". The balloted 2022 and 2026 texts keep the clause, and the certifiers defer
  to it or say the same ([where the clock starts][clock], [the clauses][clauses]).
- **#1830.** The delay line gave the code's band as the times a delay may fire at. It is a pass mark for a motor
  type's test firings. Of 69 logged field flights, 9 fell outside it ([flown delays][flown]). Of 40 motors of certified
  types timed by Tripoli Motor Testing, 12 did, 11 of them early ([the study][tmt]).
- **#1870.** The warning of a part wedged in a nose cone lacked the packed-part warning's clause on the margin.
  Pull request #2168 ([ADR-451][adr-451]) added it with its tests, and left the issue open.
- **#741.** A canopy flies one $C_{D0}$ at every speed. Knacke's curves by speed put a flat circular
  canopy above the default's 0.775 at a main's speed, and below it on short lines ([the note][small]).

**Decision.**

1. **A canopy on the fill constant is full at whichever comes first: $n D_0$ through the air since it opened, or
   $n D_0/v$ from its speed then.** Its drag area grows as $(\max(s/s_f,\,t/t_f))^j$, with $s$ the distance through the
   air.
   - At speed the time comes first: from 12 m/s (39 ft/s) moving level, and from 23.3 m/s (76 ft/s) straight down, where
     the rocket still speeds up at first. From 20 m/s (66 ft/s) up the peak load reads up to 3% under the time law's
     for that canopy and weight, and up to 4.2% under for 12 other pairs. A test pins the first and one near 4%.
     Straight down, the distance alone reads it 6% lower at 30 m/s (98 ft/s) and 10% lower at
     60 m/s (197 ft/s): the side that flatters a harness.
   - Below about 9 m/s (30 ft/s) moving level, or 7 m/s (23 ft/s) straight down, it reads lower still: by up to 14%
     and 5%, at loads under 145 N (33 lbf). For a rocket of 12 kg (26 lb) that is up to 28% and 22%. There the time
     law let the rocket speed up first.
   - Near rest the distance comes first. It is finite and continuous as the speed goes to zero, so ADR-012's special
     case goes.
   - A device that a filling canopy releases goes when that canopy would have been full, though a third device
     has cut the canopy away by then. That was so with a filling time, and stays so with the distance.
   - Openings on the other laws, at once or over a set time, are flown as before.

2. **Every charge on a motor's delay runs from the burn's end:** the last time the curve falls through 5% of its peak,
   which `Curve` already finds for the burn time. That covers a recovery device, a separation, a `.ork` stage lit
   by the charge below it, the optimum delay, the delay line's band and the note on a charge nothing uses.
   - `Trigger::Burnout` stays on the curve's last point, where the thrust ends. It names an event, not a delay.
   - A charge never fires before burnout. That matters for delays of 0 alone, whose stage must be spent when it parts. The
     catalog's 924 motors with a curve list 1,702 other delays, and none is shorter than its motor's tail.
   - OpenRocket 24.12 counts from the last point. The comparison with it now shows that difference, sized by each
     motor's tail, beside the others it names. Copying its clock would hide a real difference.

3. **The delay line gives the coast from the burn's end,** so its first figure is the delay that fires at apogee, and says
   what its band is. The JSON keeps `coast_s`, from burnout, and gains `optimum_delay_s`. The motor
   guide stops asking for two ends that suit. It asks for room past the short end, and shows `hpr mc --delay-sd` with
   the 1.03 s that 30 logged flights show.

4. **#741 is documented and pinned, not modeled.** The recovery page gives Knacke's figures by page and both signs. Each
   descent output's description says that one coefficient flies at every speed, and which numbers that
   flatters. A test flies both cases. The warning stays, naming the closed issue, as #585's, #1788's and #1790's do. A
   coefficient that changes with speed waits for data on hobby canopies with stated lines.

5. **The wedged-part warning names [#367][i367],** the open issue on how far such a part's mass would move.

6. **Release 0.2.0's known gaps stay as the release had them.** The changelog's tables were held to the live
   record of the sort, so a fix would have erased a gap that 0.2.0 still has. A fixed issue's closed entry
   now carries `listed_as`, the sort its row had, and the test counts those with the rows. The entry gains a list
   of what is fixed since, and the test asks it to name each.

**What moves.**

| Flight | Before | Now |
|---|---|---|
| 1.5 m canopy opened moving level at 1 m/s, 8.3 kg | full after 12 s and 216 m, top speed 29.3 m/s | after 1.62 s and 11.8 m, top speed 11.7 m/s |
| L400W with a 10 s delay | fires at 25.94 s | at 22.29 s |
| The guide rocket on its H170M-10 | charge 0.52 s after apogee | 0.31 s after |
| The same on an H125 with an 8 s delay | opens climbing at 14.1 m/s | at 14.6 m/s |
| The H54 rocket of *Your own rocket*, 10 s delay | charge at 13.50 s and 5.5 m/s; apogee 1,144.5 m | at 13.13 s and 9.2 m/s; 1,142.7 m |

**What was considered.**

- **The distance alone for #1811.** It reads a fast opening's peak load low, and moves flights the time law already
  covers.
- **A floor on the speed in $n D_0/v$.** It has no source, and the answer would turn on the floor chosen.
- **OpenRocket's clock for `.ork` files alone.** One design would then fire at two times, by the file it came from.
- **A default $C_{D0}$ of 0.85 to 0.90.** It suits 45 in canopies on long lines, and turns the landing energy to
  the flattering side on more short-lined ones.

**Consequences.** #1811, #1813, #1830 and #1870 leave [the record][record]'s rows, and their warnings no longer
print. #741 keeps its row. Charges fire sooner by each motor's tail, so the outputs on the guide pages were written again.
The library loses `KnownIssue::FillTimeFromLineStretch`, `KnownIssue::DelayFromCurveEnd`, `IssueDetail::DelayClock`,
`delay_clock_issue_warnings`, `InflationIssue` and `Inflation::issues`. It gains `OptimumDelay::burn_end_s`,
`SolidMotor::burn_end_s`, `SolidMotor::charge_after_burnout_s` and `ork::retime_charges`. That is a change for a minor release, not for a patch.

A dispersion that stretches a `.ork` motor's burn moves a parachute's charge with the stretched curve, while a stage
lit or dropped by a charge keeps the file's. The two part by the tail times the stretch: 6 ms at the median tail and
a 9.2% stretch.

A `.hpr` holds the times its `.ork` reader worked out for each stage, on the old clock if a release before 0.3 wrote it. A parachute's
charge is timed as it flies, so one charge would have fired at two times. The reader works such a time out again when it is
the one they saved, and keeps any other. A time set by hand to exactly theirs is worked out again too.

A delay shorter than its motor's tail fires at burnout, later than its label says. Before apogee that makes the
opening speed read low. In the catalog only delays of 0 are so short; one typed by hand can be.
