# ADR-494: Fins at large angles: DATCOM's curve through the stall (2026-12-21)

- **Status:** accepted; meets [M1.14e][m1-14e]; ends [ADR-011][adr-011]'s fin force of `C_Nα sin α` at every angle; amends [ADR-318][adr-318]'s one-sided stop for Prometheus 2022 alone, [ADR-168][adr-168]'s point 5, whose one flight no longer turns over in HPR Sim, [ADR-094][adr-094]'s bound on a tilted rod's margin, and how [ADR-372][adr-372]'s census and two reports are held on another platform; scores three drifts [ADR-026][adr-026] and [ADR-027][adr-027] left unscored
- **Summary:** In a 20 mph crosswind the shape of the fins' force moves a landing point by up to 8.2% of the apogee, and one apogee of thirteen by more than 1%, the bar for a model. So fins now follow the U.S. Air Force DATCOM's curve for a short wing: more than the small-angle rule at first, then a stall. Six rocket models in three wind-tunnel tests chose it, and it puts the center of pressure nearer the measured one on all six, over all the angles measured. A seventh model, a winged body scored afterwards, reads a little worse. No static margin changes. The high-angle flag's 1 s off the rail holds: thirteen example designs are back under 15° within 0.3 s.

[m1-14e]: ../decisions-and-roadmap.md#m1-14e
[m1-14b12]: ../decisions-and-roadmap.md#m1-14b12
[adr-011]: 0011-rigid-body-flight-equations-of-motion.md
[adr-026]: 0026-the-path-in-wind-rocketpys-corrected-equations.md
[adr-027]: 0027-the-normal-force-through-mach-1-supersonic.md
[adr-094]: 0094-a-tilted-launch-rod-flown-as-openrocket-records.md
[adr-143]: 0143-the-operating-envelope-and-a-stop-rule-for.md
[adr-168]: 0168-pods-powered-flies.md
[adr-179]: 0179-the-envelope-flags.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-372]: 0372-the-census-in-one-build-and-a-sets-failed-draws-by-its-five-posteriors.md
[adr-407]: 0407-another-platforms-health-card-within-a-digit.md
[adr-318]: 0318-the-2026-11-02-review-the-cause-free-apogees-tightened.md
[adr-357]: 0357-tip-off-measured-with-rocketpys-past-the-plans-bar-the-model-in-two-more-increments.md
[report]: ../../validation/reports/large-angles.md
[model]: ../physics/aero.md#fins-at-large-angles
[note]: ../research/finned-normal-force-at-angle.md
[fins]: ../research/finned-normal-force-at-angle-fins.md
[arcas]: ../research/finned-arcas-normal-force-to-21-degrees.md
[body]: ../research/body-lift-below-critical-crossflow.md
[i1052]: https://github.com/nrdptel/fusionspace-eridanus/issues/1052
[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538

**Context.** [M1.14e][m1-14e] asks what large angles of attack cost a flight in the 20 mph
(8.94 m/s) crosswind the safety codes stop at, and for a model if that is more than 1%. It also asks
how long the first moments off the rail stay steep, which tests the 1 s the high-angle flag allows
([ADR-143][adr-143], [ADR-179][adr-179]).

HPR Sim flew a fin's small-angle slope times `sin α` at every angle, with no stall
([ADR-011][adr-011]). Four research notes had gathered what wind tunnels measure on finned bodies
([the rockets][note], [the fins alone][fins], [the Arcas][arcas]) and on bodies alone
([body lift][body]). Below the stall fins carry more than that rule says. Past it, fins of
aspect ratio near 3 carry far less.

**Decision.**

1. **The cost, and the bar.** `cargo xtask large-angles` flies the thirteen designs of the tip-off
   reference in still air and in the crosswind, and writes [the report][report]. The cost is how far
   the change moves the apogee, and the landing point as a vector, in percent of the apogee: the two
   measures of [ADR-357][adr-357]. The fins'
   curve moves the landing point by up to 8.2% (Prometheus 2022), past 1% on 10 of 13, and the apogee by
   up to 1.16% (Prometheus 2022), past 1% on 1. In still air it moves neither by more than 0.13%.
   So a model is due. The body's lift, whose size no source settles, is worth as much: its least and
   most measured values move the landing point by up to 9.1% and 3.1%, the apogee by up to
   −1.59% and +0.68%.
2. **The model is DATCOM's.** A pair of fins joined at the root is a wing of low aspect ratio.
   Section 4.1.3.3 of the USAF Stability and Control DATCOM gives its normal force from 0° to 90°,
   with the maximum lift and its angle from section 4.1.3.4. An equivalent angle of attack puts the
   pair on a body: the crossing air the body speeds up, over the air along the fin. In code it is
   a factor on `C_Nα sin α` (`hpr_aero::fin_angle`), 1 at zero angle, so no zero-angle slope,
   center of pressure or static margin changes. [The model's section][model] has the equations, a
   worked example and the limits.
3. **Nothing is fitted.** The charts are read as printed. HPR Sim's own choices are stated in the
   code and on the page:
   - The leading edge's bluntness comes from the design's cross-section, and a square edge counts as
     sharp.
   - The charts are held past their ends. The two sharpest curves of one are joined to the next
     where the figure stops drawing them.
   - A fin longer than DATCOM's method takes, `(C₁ + 1) A cos Λ` past 4, gets the curve of the
     longest it does.
   - The dynamic pressure at a fin leaves out the body's speeding of the air.
   - Three fins or more take the mean over roll; one or two take the factor of a fin square to the
     crossing air.
   - The Mach 0.6 charts hold to Mach 0.8, then the factor fades to 1 at Mach 1.2. There NASA's six
     fins on a body fit `sin α` better than a factor kept to that speed.
4. **What is scored is what flies.** `sin α` for fins moves from the flight engine into
   `hpr-aero`, so a tunnel comparison and a flight use one force. `AeroModel::normal_force` at an
   angle now gives what the flight applies. The old rule stays as `FinsAtAngle::SinAlpha`, for the
   report and for earlier results.
5. **Body lift stays Jorgensen's.** Cranfield's body alone needs three tenths to a half of it. At the
   least, a crossflow drag factor of 0.25 or about three tenths, the center of pressure would sit
   nearer the tunnels' on five of the seven models. But it would sit aft of theirs in 14 of the 21
   bands of angle, by up to 0.62 calibers, the side that flatters. The Arcas models' force would read
   13% to 31% low, where it reads −4% to +6% now. No published rule says which body needs how much
   ([the note][body]), so the report flies both ends as a bracket.
6. **The 1 s stays.** Once the last guide leaves, the thirteen designs last pass 15° within 0.26 s,
   10° within 0.60 s and 5° within 0.95 s, all three Valetudo's; on any of the four normal forces flown,
   0.26 s, 0.62 s and 0.98 s. The flag counts angles past 15°, so 1 s is about four times
   the longest. It isn't shortened to fit thirteen designs: a slower rocket's ordinary exit would then
   raise the flag. ADR-179's floor, a fifth of the weight, stays too. It separates a turn-over near apogee
   from a wind layer met at speed, which nothing here measures.
7. **[Issue #1538][i1538] stays open** for [M1.14b12][m1-14b12], with its warning reworded.
   It said nothing measured which force was nearer. Now it says
   how far this one sits from the tunnels', and how far from RocketPy's.

**Which way it errs.**

- *The center of pressure.* Too far aft reads a rocket more stable than it is. Averaged over a band of
  angle, the curve's reads ahead of the tunnels' on six of the seven models, by up to 1.14 calibers. On
  Trailblazer it reads up to 0.37 calibers aft below 15°; the old rule read 0.84 aft there past 15°.
- *The center of pressure near 4°.* The averages hide points that read aft on three models. Trailblazer's
  do from 4° to 20°, by up to 0.45 calibers, where the old rule read up to 0.97 aft. The two Arcas
  models' do at 4° and Mach 0.8, by up to 0.26 and 0.28, where the old rule read no more than 0.06 aft.
  There the curve adds fin force the tunnel doesn't show, so from Mach 0.6 to 1.0 a flight a few degrees
  off its path is held steadier than before, the side that flatters. The margins HPR Sim prints are at
  zero angle and don't change, but the tunnel's slopes and centers of pressure are fitted over a few
  degrees, so the comparisons with them do: the rows are below, and the warnings #1290 and #1198 give
  the new figures. A test pins which bands and which points read aft, and by how much.
- *The apogee.* Too low could wrongly clear a waiver. In the crosswind the curve lowers it on 10 of 13,
  by up to 1.16%. Which is nearer a real flight's, nothing here says.
- *The apogees against RocketPy.* [ADR-318][adr-318] stops the build if one flown on the same drag
  reads more than 0.001% low, and asks for a new record if a sound change does that. This is that
  record. Prometheus 2022's read +1.208% and now reads −0.082%. RocketPy, given HPR Sim's release from
  the rail, its body lift and this curve, reaches 3,676.1 m against HPR Sim's 3,676.2, so the difference
  is the fins', not the flight engine's. So its stop is −0.085%, and the other eight keep −0.001%.
- *The landing point.* It moves farther from the pad on 6 of 13 and nearer on 7, so neither rule is the
  cautious one.

**Three drifts are scored now.** ADR-026 leaves a drift unscored only while a model difference puts it
past the 3% gate. Prometheus 2022's two now differ by +0.35% and −0.42%, and NDRT 2020's at apogee
by −2.67%. So all three are gated at 3%. Juno III's and Bella Lui's stay out.

**Rows that get worse.**

- Cranfield's force reads −2% to +32% by band, where the old rule read −20% to −2%. Over all angles it
  misses by 20% against 15%, root mean square, with the shortest fins and 12% against 9% with the longest. Its fins alone
  agree with the charts; its body needs less lift than Jorgensen's.
- Past 15° the two Arcas models gain nothing. The short one's center of pressure misses by 0.93 calibers,
  root mean square, against 0.91, and its restoring moment by 100% against 99%.
- The winged body's center of pressure misses by 0.21 calibers, root mean square, against 0.17, and its
  restoring moment by 19.1% against 16.9%.
- The Arcas models' slopes near zero angle, fitted over about −4° to 4° as the tunnel's were, read higher,
  and the center of pressure further aft, in calibers:

  | Model, Mach | Slope before | Slope now | Center of pressure before | Now |
  |---|--:|--:|--:|--:|
  | short, 0.6 | −4.6% | +0.3% | +0.12 | +0.22 |
  | short, 0.8 | +9.5% | +14.7% | +0.91 | +1.00 |
  | short, 0.9 | +25.0% | +29.7% | +1.34 | +1.40 |
  | short, 0.95 | +15.6% | +19.2% | +0.68 | +0.73 |
  | short, 1.0 | −6.9% | −4.6% | −0.41 | −0.38 |
  | long, 0.6 | +0.7% | +6.4% | −0.36 | −0.22 |
  | long, 0.8 | +8.9% | +14.7% | +0.07 | +0.20 |
  | long, 0.9 | +14.5% | +19.3% | +0.68 | +0.76 |
  | long, 1.0 | −8.8% | −6.2% | +2.36 | +2.41 |

  The same 13 of 37 rows are outside their bounds as before.
- A fit of a flight to its log tells less, as the wind now moves the height more. Measured once, on a run that isn't kept: on the level 1
  guide rocket's log of heights, fitted with no wind given, the drag scale's standard error is 0.041.
  On the base drag before [ADR-491][adr-491] it was 0.042, against 0.036 with the small-angle rule, and a flight flown
  with 15% more drag was fitted 13.0% more, not 14.0%. A height-only log of another rocket can leave the search unsettled,
  as it could before when the fit was told a wind of 9 m/s (20 mph).
- A fit of a track can settle on too slow a wind. The 54 mm (2.1 in) design now drifts farthest in about
  9 m/s (20 mph), so a stronger wind and a weaker one give much the same drift. Its flights in 10.5, 11 and
  11.5 m/s (23 to 26 mph), fitted from calm air, read 8.3, 7.6 and 6.8 m/s. With the small-angle rule they read 10.1, 10.6
  and 11.1. Only the last flight is kept in a test; the others were fitted once. The last two's intervals miss the true wind and nothing is said. Told a wind of 11.5 m/s, the fit
  finds it. These winds are past the 8.9 m/s (20 mph) the safety codes stop at and the intervals were
  tested to. `fit_from_calm_air_reads_a_wind_past_the_farthest_drift_slow` pins the gap at 11.5 m/s.
- **Five test bounds moved with these forces:**
  - On the 54 mm design's log with a track, flown past the wind scan's reach, the answer the fit stands on is the wrong one. It
    used to be a wind the other way, held under −4 m/s. It is now too slow a wind the right way, held under half the flown one:
    5.3 m/s in 12.5 and 4.5 m/s in 13. The notice of a second answer is what tells a reader.
  - Told the day's temperature, a fit of that design's flights landed within 0.02 of the flown scale. It lands within 0.025, with
    the flown scale inside its 90% interval: the most off is 1.021, for the impulse at 35 °C off a barometer.
  - On those two flights the second answer's misfit is held under half
    the standing one's. It was held under a quarter. In 12.5 m/s it is 20.3 against 46.5, where it was 15.2 against 127.8, and
    in 13 m/s 21.4 against 59.5, where it was 12.9 against 126.9. The notice still gives the better answer.
  - The test of a log that isn't the design's now fits a dual-deploy rocket's. It passes to about 2.1 m (6.9 ft), held under 2.5 m;
    the level 1 rocket's log, which the fit no longer settles on, was held under 2 m.
  - On days over 10 K warmer than standard, the drogue's rate of descent lay above its interval on 24 of 121 readings. So the
    warning of [issue #1052][i1052] says about 1 time in 5 or more, held at 19 in 100, where it said more often than 1 in 5.
- On its own drag, Prometheus 2022's apogee reads −11.4% from RocketPy's, not −10.2%, and its landing
  drift −12.5%, not −8.5%.
- NDRT 2020's drift at apogee on its own drag reads +12.7%, not +10.7%.
- **`Pods--powered with recovery deployment [C6-7; B6-0]`'s breakdown:** this example of OpenRocket's no longer turns
  over in HPR Sim, and no logged flight says which program is right. Its sustainer is unstable at zero angle, by
  −4.21 calibers at the split (0.86 s), as before. It used to turn over before apogee in both programs
  ([ADR-168][adr-168]): HPR Sim's angle of attack passed 90° at 2.26 s, and OpenRocket's record tumbles at 2.84 s. Its apogee read
  −38.42% and its largest speed −17.02%. Now the fins' force grows faster than the angle. So the sustainer settles
  about 7° off its path from 2.6 s and climbs, leaning about 35° from vertical by 4.5 s (read once off a flight that isn't kept,
  as is the 2.26 s). It reaches 234.9 m (771 ft)
  against OpenRocket's 152.7 m (501 ft), +53.83%, with its largest speed −7.45%. That is the flattering side for
  stability: a rocket that turned over now looks as if it climbs. `hpr sim` still warns that it is unstable under
  power and that its apogee is not a prediction. The first configuration, `[C6-7; 2× A3-4, B6-0]`, turned over at
  2.05 s off the record's 0.15 m (0.49 ft) rod and not off `hpr sim`'s own 1.5 m (4.9 ft) rail. Now neither configuration
  turns over off either, nor in a wind of 3 m/s (6.7 mph). Up to 1 s before apogee their largest angle of attack is 8° to 14°.
  The test that holds the staged examples within 5% names this flight, for both figures.
- **A fall with no parachute open.** The level 1 guide rocket, flown with its parachute left out, used to fall
  nose first and land at 70.8 m/s (232 ft/s). Now its stalled fins hold it tail first, 144° off its path, and it
  glides: it comes down at 10.3 m/s (34 ft/s) and hits at 16.4 m/s (54 ft/s), about 1.2 km (0.8 mi) from the pad in still air at sea level. Nothing here measured fins past
  90°, so which is right is open, and the slow one flatters. A main that opens low with no drogue is in the same fall:
  on that rocket, one set for 100 m (328 ft) opens at 16.5 m/s (54 ft/s). So the speed and load at that opening can read far too
  low. The warning on such an opening now says both are not a prediction, and both warnings say the speed can read far too slow. Tests pin the fall's
  speeds and angle, the late opening's speed, and both warnings.
- **Another platform's flights.** The curve bends where a fin stalls, so the last digits that differ between platforms now
  reach a little further. Three checks that hold a committed report to another platform's run take it:
  - The synthetic census takes one flight in the smoother's cells, with the shares made from that count, as it took one in an
    interval's test ([ADR-372][adr-372]). Linux read 64 of 749 top speeds below where macOS read 63.
  - It takes one unit of the third figure on a reading's least and most error, as on a health card's figures
    ([ADR-407][adr-407]). Linux printed −1.61 m/s where macOS printed −1.62.
  - The tip-off and large-angle reports take 0.05 mm on an apogee, a landing place or the difference of two, 1e-7 of a 500 m (1,640 ft) flight, and the
    same as a share of the apogee. On a small difference they asked for 0.002 mm. The gaps seen were up to 0.014 mm.

  Every other number in them is held as before.
- On a rod tilted 5° to 20°, HPR Sim's margin reads further above OpenRocket's, the side that reads a rocket more
  stable. At the small angle of attack OpenRocket records as the rocket clears the rod, 0.06° to 0.23°, it now reads up to
  0.011 calibers above, where it read up to 0.0048. OpenRocket's fins keep the small-angle slope there. So the test's
  bound goes from [ADR-094][adr-094]'s 0.006 calibers to 0.012.

**Alternatives considered.**

- *Keep `sin α` and state the cost.* The bar rules it out.
- *Jorgensen's form for finned bodies* (NASA TR R-474, eq. 5.3) adds a crossflow term to the slope and
  has no stall. He found it "greatly overpredicts" a winged body at Mach 0.6 past 10° to 15°.
- *Polhamus's suction analogy* (NASA TN D-3767) holds for sharp deltas up to the angle where their
  vortices burst. It too has no stall, and hobby fins are clipped deltas and trapezoids.
- *Fit a factor to the six tunnel models.* It would match them, and predict nothing about a seventh.
- *Move the fins' center of pressure aft as they stall.* DATCOM gives no method for a body and wing at
  these angles. Leaving it out reads a rocket less stable past the stall, the cautious side.
- *Read the fins' roll angle.* Worked out once from the charts, with no test: below 8° four fins' sum is within a tenth of the mean, and below 15°
  within about a quarter. Past the stall, by the roll, it can be half below it or 60% above where the tip is
  0.3 of the root or more, and two thirds below or 85% above for a pointed fin. A
  rocket rolls, and a design file doesn't say how it stands in the wind, so the mean is taken, and
  the page says how far one roll angle can sit from it.
- *Read the charts past their limits for a long fin.* It takes a fin of aspect ratio 9 to no force at
  56°. DATCOM's own method there needs the fin section's maximum lift, which a design doesn't hold.

**Not verified.** No real flight checks it. A hobby rocket's fins leave the rail at Reynolds numbers
of 0.1 to 0.5 million on the chord, where the charts are for 1 to 10 million. Of the seven models only
Cranfield's three were tested that low, and they stop at 17°, short of a stall. The measured fins are all swept back, by 18° or more. The curve's deepest stall, about two thirds to
nine tenths of the force at low speed (read once off the curve, with no test), is for unswept fins that taper to a third or less at aspect ratios
of 3 to 4. Measured wings of aspect ratio 2 and 3 lose no more than a third ([the note][fins]). So the
deepest stall is the charts' word alone.
