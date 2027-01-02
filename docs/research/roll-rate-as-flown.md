# The roll rates hobby rockets fly at, and the fin cant they imply

Rockets with straight fins still roll, because no fin is set perfectly. This note reads the roll rate from flight logs
and turns it into the fin cant that HPR Sim's [roll model](../physics/aero.md#roll-forcing-and-damping) would need to
match it. It sizes fin misalignment for [M1.14f](../decisions-and-roadmap.md#m1-14f), as an input and a Monte Carlo
spread, and asks what the logs say of the roll damping that [reads high](basic-finner-roll-damping-below-mach-1-5.md)
below Mach 1.5 ([issue #1033](https://github.com/nrdptel/fusionspace-eridanus/issues/1033)).

**In short.** 171 flights of 91 airframes were read: 109 public ones and 62 from a private collection, given here only
as totals. Roll is common, differs from rocket to rocket, and mostly stays with the rocket.
- **Rate.** At burnout the median flight rolls at **237 °/s** (middle half 87 to 587). The largest rate in a flight
  has a median of 335 °/s; it passes 360 °/s on 79 flights, 1,000 °/s on 29.
- **Implied cant.** The mean of a rocket's fins' cants has a median size of **0.16°** through HPR Sim's roll model, and
  an rms of **0.38°** (95% interval 0.28° to 0.48°; 42 airframes). Corrected for the model's low spin, 0.13° and 0.29°.
- **It is an effective cant.** A bowed fin, a one-sided bevel or a skewed shroud spins a rocket in proportion to speed
  just as cant does, so a gyro can't tell them apart. No measured angles of ordinary hand-set fins were found.
- **Damping.** Rockets take 1.83 times as long to settle into their roll as HPR Sim has them take (1.45 to 2.30; 14
  airframes). That agrees in direction with the wind tunnels, but rests on roll inertias nobody measured.
- **Apogee.** In HPR Sim as it stands, a cant of up to 1° moves apogee by 0.08% at most (seven designs). What a cant
  input buys is the roll rate itself. Coning, sized in §6, costs 0.42% at most at the median, 6.9% at worst.
- **How sure.** High in the rates, medium in the cant's spread (a heavy tail, 42 airframes), low in the damping's size.

## 1. How the logs were read

- **Model.** Roll follows $dp/dt = -(\sigma V/L)(p - kV)$: $p$ the roll rate, $V$ the speed, $\sigma$ the air's density
  over sea level's. Here $k$ is the steady roll per meter flown (°/m), and $L$ the distance over which roll settles.
- **From k to cant.** Below Mach 0.8 HPR Sim's steady roll rate divided by speed and cant depends on the fins' shape
  and the body's radius alone. The aero page's worked example, Valetudo, rolls 9.71 °/m for each degree, so 1.45 °/m on
  it would mean 0.15°. HPR Sim's own flights with fins canted 1° agree with that closed form within 1.1% on the public
  designs and within 9% on all but one of the private ones.
- **Two readings of cant.** "As HPR Sim reads" is the cant to enter in HPR Sim today to get the flown roll. "Corrected"
  is that times 0.765, as the model's steady spin [reads 22% to 25% low](basic-finner-roll-damping-below-mach-1-5.md) on
  the one measured body.
- **Window.** The coast from 0.3 s after burnout down to 40 m/s, below Mach 0.8, cut where airbrakes open; $k$ is the
  median of rate over speed there. Speed is the accelerometer's integral matched to the barometer, or the logger's own.
- **Units were tested, not assumed.** AltOS exports don't document `gyro_roll`. Four pairs with a Blue Raven, on three
  public flights, agree within 1% in °/s; three more pairs didn't line up well enough to judge. One flight's
  magnetometer turns at the same rate within 4%. Three RIT logs label radians as degrees a second. Turning their
  cross-axis rates back through the roll confirms it: the best scale is 0.96, 1.01 and 1.00 of rad/s.
- **No flight is counted twice.** 27 flights are in both sets, matched by hash, and count as public. On the 22 with
  brakes shut, two separate readers give $k$ within 4.5% at the median and 15% at most.
- **Floor.** A gyro bias left in of about 1 °/s would fake 0.001° of cant, so the sensor doesn't set these numbers.

## 2. Roll rate against speed

| Where | Flights | Median, °/s | Middle half | 90th percentile |
|---|---:|---:|---:|---:|
| Burnout, all (median 189 m/s) | 171 | 237 | 87 to 587 | 1,265 |
| Burnout below 150 m/s | 41 | 163 | 75 to 381 | 549 |
| Burnout at 150 to 200 m/s | 53 | 179 | 88 to 458 | 756 |
| Burnout at 200 to 300 m/s | 45 | 226 | 59 to 527 | 994 |
| Burnout at 300 m/s and up | 32 | 1,110 | 261 to 1,359 | 1,455 |
| Coast at 50 m/s | 159 | 87 | 33 to 176 | 268 |
| Coast at 100 m/s | 155 | 125 | 57 to 293 | 495 |
| Coast at 200 m/s | 74 | 224 | 85 to 541 | 868 |

- **Per meter.** The median airframe rolls 1.36 °/m (middle half 0.60 to 2.83; 91 airframes; largest public one 11.3),
  about four turns in a kilometer. The 101 public flights with brakes shut split evenly, 51 right-handed and 50 left.
- **Nearly in proportion to speed.** On the public coasts over 0.3 °/m, $k$ spreads 14% (middle half over median) and
  rises as the rocket slows, by 12% at the median. HPR Sim's own rises 1% to 12% (median 4%, 12 public designs),
  because the roll lags the falling speed. A longer lag (§5) would explain more of it (**Inference**).
- **The boost isn't always cant.** On the public flights the boost's $k$ is 0.96 of the early coast's at the median, and
  within 25% on 45 of 62. But 20 of the collection's 79 unclipped flights (10 airframes, 3 of the flights public)
  peaked before burnout, above 100 °/s, at over twice their coast's rate per meter. Something that ends with the burn
  turns those rockets, perhaps the motor's jet (**Inference**).
- **Airbrakes and limits.** Opening brakes cut the roll on two public flights and changed others little. Six private
  flights reached their gyro's stop, so their largest rates are lower bounds.

## 3. The cant it implies

The size of the mean cant, one value an airframe, for 42 airframes whose design gives the fins (20 public, 22 private).

| Reading | Median | Middle half | 90th percentile | Largest | Rms (95% interval) |
|---|---:|---:|---:|---:|---:|
| As HPR Sim reads | 0.16° | 0.08° to 0.37° | 0.60° | 1.12° | 0.38° (0.28° to 0.48°) |
| Corrected (× 0.765) | 0.13° | 0.06° to 0.29° | 0.46° | 0.85° | 0.29° (0.21° to 0.37°) |

- **Heavy tail.** 18 of the 42 read over 0.25°, 7 over 0.5° and one over 1°. A normal spread of 0.38° would put the
  median at 0.26°, so it overstates the typical rocket. Without the two largest, the rms is 0.31°.
- **One fin.** Roll gives only the mean over the fins. If each of $N$ fins erred alone, one fin's spread would be
  $\sqrt{N}$ larger, 0.71° (0.50° to 0.91°), or 0.55° corrected (**Inference**). Fins set by one jig share their error,
  so the mean's spread is the one to use for a fin set.
- **It stays with the rocket.** 18 public airframes flew again, and 15 rolled the same way every time. In the whole
  private set, 23 of whose 85 flights are also public, 14 of 16 did. There the cant differs by 0.12° (standard
  deviation) between flights of one airframe, and by 0.25° between airframes. So a Monte Carlo should draw one cant for
  the rocket, and not a new one for each fin or flight (**Inference**).
- **Fin count.** Four fins read 0.24° at the median (16 airframes) and three 0.15° (26): too few to call.

## 4. Against build tolerances

- **Some measured fins are straighter.** One student team's dial indicator read +0.035°, +0.042°, +0.031° and −0.032° on
  its four fins [1], a mean of 0.02°. Others, with jigs or machined parts, report up to 0.1° to 0.3° [1, 2].
- **Kits state no angle.** None of 86 cached kit texts that mention fins (some are duplicates) gives an alignment
  tolerance. The UK Rocketry Association's guidance allows 2° a fin [3].
- **What a loose fit allows** (**Inference**). A fin with 0.5 mm of play over a 200 mm root can sit 0.14° off, and with
  1 mm, 0.29°. Over an 80 mm root the same play allows 0.36° and 0.72°.
- **Other causes that look like cant** (**Inference**, thin-airfoil theory). A 1 mm bow in one of three fins is worth a
  mean cant of 0.69° on a 66 mm rocket, 0.28° on a 4 in and 0.19° on a 6 in. A fin beveled on one side only acts the
  same way. Two teams that looked for the cause of their roll found fins that weren't flat, or might have warped [4, 5].
- **What others assume.** No measured spread of roll cant was found. Box, Bishop and Hunt use 0.0087 (0.50° if in
  radians), one standard deviation on one cant for the whole fin set, and call it an expert guess [6]. The 0.003° to
  0.07° in [dispersion sigmas](dispersion-sigmas.md) for professional rockets is of fin errors that tip the path.
- **Reports agree with the logs.** Seven flights by five teams that published a rate imply 0.01° to 0.43° as HPR Sim
  reads. Five of seven speeds are assumed, one flight is supersonic, and teams that write of roll had more than most.

## 5. What the logs say about roll damping

A rocket that leaves the rail without spin takes a distance $L$ to catch up with its steady roll. $L$ is the roll
inertia over the damping, so too much damping in the model makes $L$ too short. HPR Sim's $L$ runs from 3 to 48 m here.

- **The logs lag more than HPR Sim.** The best-bounded fits ($R^2$ of 0.9 or more, a narrow interval) give 1.83 times
  HPR Sim's $L$, as a geometric mean over 14 airframes (95% interval 1.45 to 2.30; 10 public, 4 private). Thirteen of
  the 14 are at 1.0 or more. All 18 bounded public boosts give 1.59 by airframe, against 1.74 for the best 13.
- **That is the wind tunnels' direction, and the sizes overlap.** On the Basic Finner, HPR Sim's damping reads
  [66% to 138% high](basic-finner-roll-damping-below-mach-1-5.md) from Mach 0.2 to 1.0, a ratio of 1.7 to 2.4.
- **No single log settles it.** Of 13 public boosts, four intervals hold HPR Sim's $L$, four hold twice that, and five
  hold neither. The gyro's noise is not the limit: $k$ itself drifts during the boost.
- **What could fake it.** A roll signal 50 ms late brings the public median from 1.46 to 1.02. No roll inertia here was
  measured, and one too low in the design lengthens the lag in the same way. Three of the 14 designs state a stage's
  mass but not where it sits, so HPR Sim gives some of it no roll inertia; without them the mean is 1.74 (1.40 to 2.16).
  With a generous ceiling on inertia, the collection's ten ratios, six of them public flights, fall from a median of
  1.82 to 1.11. So the direction is fairly firm and the size is not (**Inference**).
- **A trap in old files.** Six private designs that override a whole stage's mass store 3 to 5 times HPR Sim's roll
  inertia, all saved by OpenRocket 15.03. Four saved by 24.12 or later agree within 19%, as
  [intended](../physics/design.md#overrides).

## 6. What cant does to a flight in HPR Sim

- **Apogee: negligible as modeled.** Seven public designs were flown with their fins canted 0°, 0.15°, 0.43° and 1°, in
  calm air and in a 5 m/s wind. The largest change in apogee was +0.075%, on the lightest high-power one in the wind.
- **The drag of rolling is left out.** Tilting each strip's lift back by its own angle adds 0.02% to the drag
  coefficient at 0.38° of cant and 0.14% at 1.12° (**Inference**, strip theory). A published estimate for a Mach 3
  rocket is larger, 0.56% to 0.88% of its drag at 0.5° [5]. By the [bias note's](apogee-bias.md) −0.31% to −0.57% of
  apogee for each 1% of drag, that larger one would take 0.2% to 0.5% off apogee (**Inference**).
- **Coning costs little at the median, more on a few.** The flights above lose nothing to it, so HPR Sim reads high by
  what real ones lose. The [steady-angle note](coast-steady-angle-of-attack.md#5-what-a-steady-angle-costs) puts that at
  0.05% to 0.42% of apogee at the median and 0.9% to 6.9% on the worst of the private coasts, if all it reads that
  turns with the body is angle (**Inference**). The same author blames a cone of 3.5° to 7° for lost altitude [5]. That
  is a [horizon's tilt on video](coast-angle-of-attack-literature.md#3-project-r-read-again) and bounds no such angle.
- **An off-axis thrust is barely averaged** (**Inference**). HPR Sim flies one only [when given](../physics/asymmetries.md), and a misaligned motor's turn is
  [set early](hobby-thrust-misalignment.md). At its steady rate a median rocket turns under 90° in its first 60 m.

## 7. Roll near the pitch swing

Both the roll rate and the [pitch swing](pitch-wavelength-from-gyro-logs.md) scale with speed, so their ratio is
$k\lambda/360$, with $\lambda$ the meters flown in one swing. At $\lambda$ = 50 m they meet at 7.2 °/m.

- **Few flights are near it, if 50 m is typical.** That length comes from one public flight. With it, 14 of 171 flights
  (8 airframes) hold a $k$ between 5.0 and 9.4 °/m, within about 30% of the meeting point. The median roll is about a
  fifth as fast as the swing.
- **More cross it somewhere.** The [coast note](coast-angle-of-attack.md#3-what-papers-and-reports-add) counts the roll
  crossing the swing's line on 16 of 33 flights, a different set. It follows each coast to the top, as the pitch
  frequency falls. The count above asks who is near, by one $k$ read above 40 m/s and one 50 m swing.
- **The danger is known, the margin isn't.** NASA's Nike Apache study says never to hold the roll at the pitch
  frequency, where the angle of attack usually grows 15 times or more [7]. No published numeric margin was found. River
  City's report has roll and pitch meeting near 0.6 Hz, by eye [4].

## What this suggests

- **Fin cant as an input, zero by default, and a Monte Carlo spread for the rocket.** A zero-mean normal of 0.38° on the
  mean cant matches today's roll model, drawn once a rocket. If the damping and the forcing are both corrected, 0.29°
  goes with them; correcting the damping alone would call for about 0.16° to 0.23° (**Inference**). The spread and the
  model must change together, or the flown roll rates are lost. Expected effect on apogee as modeled: under 0.1%.
- **For a rocket with a gyro log,** its cant is $k$ over the roll per meter at 1°. One flight usually predicts the next
  one's direction, and its size to about 0.17° (one standard deviation, **Inference**).
- **For M1.14f,** cant alone moves apogee negligibly as modeled. The drag of rolling is the open part; §6 sizes coning.

## Open questions

- A measured roll inertia beside a 100 Hz gyro log would turn the damping's direction into a size. None was found.
- What turns a quarter of the collection's flights in the boost (motors not compared), and how much of $k$'s rise in the
  coast is more than lag.
- Answered since: the Basic Finner's low spin [holds on thin, swept fins](fin-cant-spin-and-damping-measured.md).
- The measured cant of ordinary hand-built kits (none found, no forum searched), and whether how fins attach matters.

## Sources

Read 2026-12-15. Licenses: the private collection allows aggregates only, its sources credited together
([ADR-151](../decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)). [7] is US government work. For the
rest of the numbered sources no license was found or checked: cite only.

**Public logs** (GitHub unless named). MIT: NCSU-High-Powered-Rocketry-Club/AirbrakesV2, EamonTracey/apogee2,
rlhatcher/rocketry-files, RIT-Launch-Initiative/flight-data, RMIT-Hive-Rocketry/GCS, RocketPy-Team/RocketPy. CC BY 4.0:
werocketry/post-flight-analysis. GPL-3.0 data, for statistics only: AerospaceNU/rocket-flight-data,
catsystems/euroc23-team-data. Creative Commons on the home page only, no variant, so cite only:
<https://dofpro.org/RCK/fltdata/FlightData.html>. No license, cite only: NUSTARS/launch-vehicle and /ADS,
<https://ncsurocketry.org/launch-catalog/>, saividyud/NASA_25-26_Rocket_Simulations, ISSUIUC/flight-data,
Mines-Rocketry-Club/JEFF-modular-rocket-system, prs2026/Procyon, Volta-Rocketry/CUBESAT-2026, lehangajanayake/ARD,
WVU-Experimental-Rocketry-Club/Active_Drag_2024_2026, njitrocketry/irec26-flight-data and /irec26-test-data,
VoicefulEmu/DataAnalysisSnowbirdTest, gregoryw3/Pico-FreeRTOS.

1. ESRA team reports, 2024: Team 151 p. 10, Table 3. 2025: Teams 208 p. 18 and 600 p. 15.
   <https://www.soundingrocket.org/2024-sa-cup.html>, <https://www.soundingrocket.org/2025-irec.html>
2. Georgia Tech GTXR fin jig, within 0.1° of 1.6°. <https://nmurcin.github.io/projects/fin-development/>
3. UK Rocketry Association, TPS-32, p. 8.
   <https://ukra.org.uk/wp-content/uploads/2024/09/tps-32-additional-technical-guidance.pdf>
4. River City Rocketry, 2016–17 FRR, pp. 61, 88–90. <https://www.rivercityrocketry.com/> (archived copy)
5. Rogers, *High Power Rocketry*, July 1997, pp. 43–46. <https://www.rasaero.com/dloads/OuR%20Project%20R%20Rocket.pdf>
6. Box, Bishop and Hunt, 2011, Table 7, p. 27. <https://eprints.soton.ac.uk/73938/>
7. Galloway, Nike Apache roll study, pp. 18–21, 34. <https://ntrs.nasa.gov/citations/19660015111>
