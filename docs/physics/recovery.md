# Recovery

See how HPR Sim brings a rocket down under a parachute or a streamer or by tumbling, and where each
part drifts and lands.

## In short

- **What it models:** how a rocket comes down under a parachute, a
  [streamer](../glossary.md#streamer) or tumbling. It covers when each device fires, how a canopy
  fills and the descent in the wind. A stack can split into parts
  ([separation](../glossary.md#separation)), or let out a nose cone or a payload
  ([ejection](../glossary.md#ejection)), and each part lands.
- **Sources:** Knacke's *Parachute Recovery Systems Design Manual* (1991) for parachutes;
  Carruthers and Filippone's streamer tests (2005) and the OpenRocket technical documentation for
  streamers and tumbling.
- **How well it is validated:** against another simulator and against drop tests. Four public
  flights' descent rates under the main parachute are listed beside their logs'
  ([residuals report][residuals]). The simulated rate runs from 1.49 m/s (4.9 ft/s) slower
  than the log's to 1.07 m/s (3.5 ft/s) faster, and slower is the side that flatters a landing.
  A fifth log's, Genesis's, is withheld, as its last seconds fell faster than its mean.
  Each difference is the simulation's and the log reading's together. No error over the four is
  worked out as one number yet: that is for [M2.12, descent rates against the logs][m2-12].
  [The canopies](log-readings.md#the-canopies) gives the rule that reads a log's descent rates
  and its main's opening. It also says which flights the opening was checked on, and that the
  opening's bound leaves out the time a canopy takes to fill
  ([issue #779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)).
  - The descent under a parachute matches [RocketPy](../glossary.md#rocketpy)'s for five example
    rockets, started from the same state near apogee. All 30 metrics are within 3%, the largest
    +2.865% ([validation report][report]). [Drift](../glossary.md#drift) is measured from that
    shared start, not from the pad.
  - That comparison flies RocketPy's gravity formula and RocketPy's way of interpolating the wind.
    HPR Sim's defaults differ from both: the full gravity vector, and a wind table interpolated
    by speed and direction. Under HPR Sim's own gravity, Calisto's drift read a little closer,
    once, before the comparison switched (Against RocketPy, below); no test pins that. What
    HPR Sim's default wind interpolation does to drift has not been measured.
  - Against measured drop tests, tumbling is −10 to +19% off, and the default streamer model
    predicts a descent +9% faster than Kidwell's one flat streamer.
  - A `.ork` file's parachutes and streamers fly as [OpenRocket](../glossary.md#openrocket) flies
    them. The landing speed is within 0.03% of OpenRocket's on 50 of its 53 example flights and
    within 0.2% on all 53. Leave out the *Base drag hack*'s three and one whose unstable sustainer
    climbs far higher in HPR Sim. The flight time of the other 49 is −5.14% to +2.90% off. One
    misses the 5% target, since its apogee is lower than OpenRocket's
    ([From an OpenRocket file](#from-an-openrocket-file)).
  - Ejected pieces are a nose cone or payload that lands on its own
    ([ejection](../glossary.md#ejection)). They are checked against exact answers only: no
    simulator or flight has been compared with them yet.
- **What it leaves out:**
  - A fall with nothing open can read far too slow. HPR Sim can glide the rocket down tail first, and no
    measurement here checks that. The level 1 guide rocket, flown with no parachute, hits at 16.4 m/s
    (54 ft/s). The model before this one had it fall nose first and hit at 70.8 m/s (232 ft/s). A main that opens late with no drogue opens in
    that fall too, so its speed and load can read far too low. Never read either as a safe speed
    ([Broadside and tail first](aero.md#validity-and-open-questions)).
  - Three effects on the [opening load](../glossary.md#opening-load) are left out. One is the drag
    overshoot as a canopy fills. Another is the way a light rocket slows while it fills, when the
    canopy opens at once (the default). The third is the snatch load at
    [line stretch](../glossary.md#deployment): the shock cord's pull when the separated sections
    first take up the slack, before the canopy fills.
  - The snatch load can exceed the reported peak. It grows with the sections' relative speed, the
    cord's stiffness and the sections' masses (AFFDL-TR-78-151, p. 337). Three public flights of
    two small rockets on Kevlar cord were logged at 500 Hz. At all three drogue events, the
    acceleration as the cord paid out read 2.3 to 11 times the default `Instant` load
    ([Inflation](#inflation)). At two of three mains it read 1.9 to 4.3 times; the third showed no
    pulse above the charge's tail. These are 50 ms means of one accelerometer, not cord tensions,
    and a mean that long reads a short pulse low.
    That accelerometer can't tell the cord's pull from the tape on its folds breaking
    ([the snatch-load research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-snatch-loads.md),
    §6).
  - So the simulator's peak opening load is no safe bound either way. Don't size recovery
    hardware from it: use a dedicated opening-load method and the hardware's own ratings.
  - Airframe drag: a separated body falls with no drag until its device opens, so its
    [deployment](../glossary.md#deployment) speed can read high after a long fall. It can also
    read low: a part split off while climbing, whose device opens later by a timer or the motor's
    delay, coasts higher with no drag, so it is still near its top when a real part, slowed by its
    airframe's drag, has already turned and is falling. If its device opens then, it opens slower
    than a real part's would. That takes a part whose drag is large for its mass, a light nose cone
    rather than a heavy payload. The airframe's own drag under a canopy is left out too. The same
    holds for an ejected piece. Knacke's steady descent adds the load's drag to the canopy's
    (*Parachute Recovery Systems Design Manual*, NWC TP 6575, §4.5.1). Leaving it out makes the
    descent under a device read fast and the wind's drift read short, the side that flatters a
    field's size. It matters most under a small drogue. Flown with the airframe hanging level,
    Valetudo's landing under a 12 in drogue moves from 95 m (312 ft) to
    196 m (643 ft) downwind
    ([what the airframe's own drag would add](#airframe-drag)). `hpr sim` prints such a second
    landing under its landing line.
  - Canopies open together: after the main opens, its drag area and the drogue's are added, as
    OpenRocket adds them. Any drag the two cost each other is left out. Knacke reports such a
    loss for canopies clustered side by side, in his section on clusters. For a drogue flying
    beside an open main, [a research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/drogue-beside-main-drag.md)
    estimates that it adds 50% to 90% of its own drag, from a measured wake and 14 drogues seen in photos. The real fall under both is then 0.5% to 2.7% faster
    than the simulated one on typical designs, so the landing speed reads low, the side that flatters
    it. Should the drogue add nothing, it is 9.5% faster with a drogue a fifth of the main's drag
    area. No flight checks that estimate. `hpr sim` warns of it
    ([#2133](https://github.com/nrdptel/fusionspace-eridanus/issues/2133)).
  - The push of a separation's charge on the two stages (an ejection's is modeled, a
    separation's is not).
  - [Added mass](../glossary.md#added-mass) (air carried along), the swing (the attitude freezes at
    deployment), and streamer pleats (+58% fast against a drop test of a pleated one).
  - [Tumbling](../glossary.md#tumble-recovery) is used far outside its fit, in speed and in length: Valetudo falls at 36.4 m/s (119 ft/s),
    against descent rates of 5.0 to 6.6 m/s (16 to 22 ft/s) in the drop tests it was fitted to, and those
    models were 2.3 to 2.8 times as long as wide, where high-power boosters run about 5 to 20. A nose cone tumbling on its own is outside it too.
  - `hpr sim` warns of the descent's known issues by name on each flight that meets them: a
    parachute's one drag coefficient at every speed (#741), the airframe's drag left out under a device
    (#756), a streamer's pleats (#1165), an opening shock no measured hobby opening checks (#1038),
    a streamer past its correlation's fit or a motor's curve flown as measured at every air
    pressure (#1264), a motor's thrust corrected from a test stand assumed at sea level
    (#2073), and a drogue still open beside a main (#2133). [Its warnings](#its-warnings) gives each one's condition.

## Code and sources

Code: [`hpr_sim::recovery`](../api/hpr_sim/recovery/index.html) in the API reference
(`crates/hpr-sim/src/recovery.rs`), and the descent branch of `crates/hpr-sim/src/dynamics.rs`.
Decisions: [ADR-012][adr-012] (parachutes and the descent), [ADR-013][adr-013] (streamers and
tumble), [ADR-014][adr-014] (separation), [ADR-153][adr-153] (a `.ork` file's recovery, flown
by [`hpr::ork::recovery`](../api/hpr/ork/fn.recovery.html)).

Sources:

- T. W. Knacke, *Parachute Recovery Systems Design Manual*, NWC TP 6575 (1991), for canopy drag
  coefficients, filling times, drag-area growth and the equilibrium descent speed. Its title page
  limits distribution, so it is cited, never redistributed (`docs/VALIDATION.md`).
- E. G. Ewing, H. W. Bixby and T. W. Knacke, *Recovery Systems Design Guide*, AFFDL-TR-78-151
  (1978), p. 337, for the snatch load when two bodies take up a connecting cord. The simulator
  doesn't model it.
- RocketPy 1.13.0 (MIT), `rocketpy/simulation/flight.py:2710-2790` and
  `rocketpy/rocket/parachute.py`, for the point-mass descent that the parachute milestone
  ([M1.7a](../decisions-and-roadmap.md#m1-7a)) is compared against.
- A. C. Carruthers and A. Filippone, "Aerodynamic Drag of Streamers and Flags", *Journal of
  Aircraft* 42(4), 2005, pp. 976–982, DOI [10.2514/1.9754](https://doi.org/10.2514/1.9754), for
  streamers.
- The OpenRocket technical documentation v13.05 (CC BY-SA): Appendix C for streamers, §3.5 for
  tumbling bodies, and §4.2.5 for a `.ork` file's parachutes and descent.
- C. Kidwell's drop tests (2001), a research report for NARAM-43, the National Association of
  Rocketry's annual meet. Both streamer models are checked against this measurement.

## Drag of each device

Drag of a parachute, a streamer and a tumbling body.

### Drag area

A device's drag is set by its [drag area](../glossary.md#drag-area) $C_D S$, in m²: a drag
coefficient times the area that coefficient is measured on. The simulator takes it in one of two
ways:

- Given directly (`DeviceDrag::DragArea`), which is RocketPy's `cd_s`.
- From a canopy (`DeviceDrag::Canopy`): $C_D S = C_{D0} \cdot \pi D_0^2/4$. Here $D_0$ is the nominal
  diameter and $C_{D0}$ the drag coefficient on the **nominal** area $S_0 = \pi D_0^2/4$. That is
  Knacke's convention (printed page 5-2; $D_0 = \sqrt{4 S_0/\pi}$, so $S_0$ includes the vent and every opening).

`CanopyType` carries Knacke's printed data for thirteen canopy types:

- The $C_{D0}$ range (Table 5-1 for solid textile canopies, Table 5-2 for slotted). Knacke prints
  a **range** for every type and no single value. The simulator's default is the middle of the range
  (flat circular: 0.75 to 0.80, so 0.775).
- The fill constant $n$ (Table 5-6). It sets how far the canopy moves through the air while it
  fills: $n$ nominal diameters ([Inflation](#inflation)).
  The simulator takes it from the table's *unreefed* column, for a canopy that opens freely.
  (Reefing is a line round a canopy's edge that holds it partly closed at first, to cut the opening
  load.)
- The drag-area growth exponent of Pflanz's method (Figure 5-51). Pflanz's method, in
  Knacke's manual, works out the opening force with a drag area that grows as a power of the time
  since line stretch.
- The infinite-mass opening-force coefficient $C_x$: the peak force as the canopy opens, over
  its steady drag at the same speed. It is defined for a load so heavy that it doesn't slow while the canopy
  fills. The simulator reports it; its equations don't use it ([Inflation](#inflation)).

Where Knacke prints "insufficient data" the simulator has `None`, and the user has to supply the
number.

#### Which way one drag coefficient errs

**With the default, the drift reads short on long lines, and the landing energy reads low on short
ones.** A canopy's true $C_{D0}$ changes with its descent speed and its lines' length. The simulator flies
one figure at every speed, the middle of Table 5-1's range, 0.775 for a flat circular canopy. That table
gives no speed. The same manual's curves against speed put solid canopies higher, at about 0.85 to
1.05 at 15 to 20 ft/s (4.6 to 6.1 m/s), where a main comes down:

- **Large canopies**, 24 to 100 ft (7.3 to 30 m) across: solid flat circular, conical and triconical
  ones have a drag coefficient of about 0.95 to 1.05 at descent speeds of 15 to 20 ft/s (4.6 to 6.1 m/s), and
  about 0.75 at 30 ft/s (9.1 m/s) (Figure 5-24, printed page 5-25).
- **Hobby-sized canopies**, 45 in (1.15 m) across: a flat circular one has a drag coefficient of 0.91 at a descent
  speed of 15 ft/s (4.6 m/s), 0.84 at 20 and 0.80 at 30 (Figure 5-16, printed page 5-16). Figure 5-18 (printed
  page 5-18) gives drag coefficients of 0.97 and 0.85, at 15 and 20 ft/s, for what is likely the same canopy.
- **The cause** is a change from swinging to gliding as the canopy slows (printed page 5-18).
- **Short lines take drag away.** By the printed curves of Figures 5-19 and 5-20, lines 0.6 times as long as
  the canopy is wide cost it 12% to 20% of the drag it has on lines as long as it is wide. The loss of
  20% of the drag was measured on an extended-skirt canopy; a flat circular one loses less there.

So the way the default errs depends on the lines, and on each kind it flatters one number:

| a flat circular main | its true drag coefficient, $C_{D0}$ | descent time and drift, against Knacke's curves | landing energy, against his curves |
|---|--:|---|---|
| lines about as long as the canopy is wide, 15 to 22 ft/s (4.6 to 6.7 m/s) | 0.83 to 0.97 | **read short**: the real ones are 3.5% to 12% longer | reads 7% to 25% high |
| lines 0.6 times as long, 20 to 22 ft/s (6.1 to 6.7 m/s) | 0.66 to 0.75 | read long: the real ones are 2% to 7% shorter | **reads low**, by 3.5% to 14%: the real one is 4% to 17% higher |

- The bold cells are the flattering side. For a field's size, allow for a longer drift. For the landing
  energy on short lines, allow for a harder landing.
- The sign turns where the ratio of the lines' length to the canopy's width is about 0.72 to 0.79 at 20 to
  22 ft/s, and a ratio near 0.6 at 15 ft/s.
- At one load, a descent's time goes as $\sqrt{C_{D0}}$ and its landing energy as $1/C_{D0}$. A
  test flies both rows and checks each direction and size.
- The canopies are from one 1949 series whose line length isn't printed, so both rows are inferences
  ([small canopies' speed](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/small-canopy-speed-cd.md),
  §1, §4 and §6).
- **Other canopies go other ways.** On eight university flights with no reported fault, one maker's mains
  showed 0.90 to 1.50 times their table's drag area. Five more read above 1.5, and were set aside as
  likelier errors of measurement. Two other makers' mains showed 0.54 to 0.85 times, on five flights. At 0.54
  the rocket lands with 1.85 times the energy its table gives. So a maker's figure can flatter the landing far
  more than short lines do ([parachutes' low end](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/parachute-low-end-factor.md), §1 and §2).
- A `.ork` file's parachute flies the file's own drag coefficient, one figure at every speed too.

Issue #741's warning says this beside the descent numbers of every flight that opens a parachute ([Its warnings](#its-warnings)).

RocketPy's default parachute $C_D$ of 1.4 is not a $C_{D0}$ in this sense. It is a hemispherical
canopy's coefficient on the projected area. RocketPy uses it only to turn `cd_s` into a radius for its
added mass. Knacke's hemispherical range on $S_0$ is 0.62 to 0.77.

### Streamers

A [streamer](../glossary.md#streamer) is a strip of fabric of length $l$ and width $w$, so a
planform (one-side) area $S = lw$ and an aspect ratio $\mathrm{AR} = l/w$. `StreamerModel` picks the
correlation, the curve fitted to measurements that gives its drag coefficient:

- **`Filippone`** (the default), on $S$. It comes from wind-tunnel tests of cotton streamers
  **clamped at the leading edge**. The tests ran at $\mathrm{AR}$ 3.3 to 30 and 6 to 18.9 m/s (20 to 62 ft/s). The paper fits one power curve per
  planform area, and prints all three:

  | nominal planform area | curve | where |
  |--:|---|---|
  | 0.025 m² | $C_D = 0.561\, \mathrm{AR}^{-0.480}$ | eq. 2 (Figure 2's trend reads $0.561\, \mathrm{AR}^{-0.4795}$) |
  | 0.05 m² | $C_D = 0.6514\, \mathrm{AR}^{-0.6075}$ | the trend line on Figure 3; the text does not repeat it |
  | 0.075 m² | $C_D = 0.405\, \mathrm{AR}^{-0.494}$ | eq. 1 (Figure 4 reads $0.4046\, \mathrm{AR}^{-0.494}$) |

  The simulator interpolates between *neighboring* curves, linearly in the logarithm of the
  area ($\ln S$). Outside the fitted areas it holds the end curve. Both are the simulator's choice,
  not the paper's. All three curves are needed, because $C_D$ is far from linear in $\ln S$. At
  $\mathrm{AR} = 3.3$, the middle area's $C_D$ (0.315) sits 0.3% *below* the smallest area's (0.316), not
  partway down to the largest's (0.225). A straight line in $\ln S$ would put it 63% of the way
  there. Blending only the two end curves would read 18% low there.

  Three of the paper's own findings bear on how to read it, and none is in its curves:

  - a **free** leading edge gives more drag than the clamped mounting these curves come from;
  - lighter, smoother fabric gives less (polyester at 64 g/m² against cotton at 177);
  - at the largest area it finds a [drag crisis](../glossary.md#drag-crisis) near $\mathrm{Re}$ =
    7.2e5. That is a sudden change in the drag coefficient over a narrow range of
    [Reynolds number](../glossary.md#reynolds-number).

  A rocket's streamer is free and light, so the first two pull in opposite directions.
- **`OpenRocket`**, on $S$:

  $$
  \begin{aligned}
  C_{Dm} &= 0.034\, \frac{\rho_m + 25\,\mathrm{g/m^2}}{105\,\mathrm{g/m^2}} \\
  &\quad \cdot \frac{l + 1\,\mathrm{m}}{l}
  \end{aligned}
  $$

  with $C_{Dm}$ the streamer's drag coefficient on $S$, $\rho_m$
  the fabric's mass per square meter (Appendix C, eq. C.6, printed page 117). It was fitted to
  model-rocket streamers. The fit covers $w$ 0.01 to 0.09 m (0.033 to 0.30 ft) and $l$ 0.2 to 1.0 m
  (0.66 to 3.3 ft). It covers 10 to 80 g/m² and 6 to 12 m/s (20 to 39 ft/s). Its stated error is 12
  to 27% on an independent set. It is the only one of the two that uses the
  material.

#### Which model is right?

The two disagree by a factor that depends on the fabric. At $\mathrm{AR} = 10$ and $l = 1.016\,\mathrm{m}$ the ratio
of their drag areas is 5.8 at 10 g/m², 3.5 at 32 and 1.9 at 80.

C. Kidwell's NARAM-43 drop tests (2001) settle it as far as one dataset can. The tests used sixteen 4 in × 40&nbsp;in
streamers, each with about 5 g at one corner, dropped 20.1 m (66 ft).

Two details of his method decide how to compare, and both were got wrong here before review:

- His rates are **distance over time**, so they are averages over the drop rather than terminal
  speeds. A 20.1 m (66 ft) drop averages 0.97 of terminal at 2.8 m/s (9.2 ft/s) but 0.89 at 5.9 m/s (19 ft/s).
- They are **normalized** to a notional 5.000 g weight: scaled to what that standard weight would
  give.

`streamer_models_against_kidwells_drop_tests` uses the notional mass and compares the same
average, from the [closed-form](../glossary.md#closed-form) fall. Each model's speed has its difference from the drop test beside it:

| case | measured | implied drag coefficient $C_D$, on $S$ | `Filippone` speed | `OpenRocket` speed |
|---|--:|--:|--:|--:|
| crêpe paper, 32 g/m², **unpleated** | 2.80 m/s (9.2 ft/s) | 0.155 | 3.05 m/s (10.0 ft/s, +9%) | 5.28 m/s (17.3 ft/s, +88%) |
| Micafilm, 42 g/m², pleated | 2.04 m/s (6.7 ft/s) | 0.338 | 3.21 m/s (10.5 ft/s, +58%) | 5.19 m/s (17.0 ft/s, +154%) |

What the table shows:

- Kidwell's crêpe streamer is the one he left flat, and a flat correlation
  predicts its speed 9% high against his drop test. Appendix C reads 88% high.
- His other materials were folded in ¾ in pleats, which more than doubles the
  drag again. **The simulator models no pleats**, so it predicts a faster descent for a pleated
  streamer, which is the safe direction for a landing.
- Kidwell's streamers are a little outside both fits: 0.1032 m² of planform against
  Filippone's largest 0.075 m². They are 0.1016 m (0.333 ft) wide by 1.016 m (3.33 ft) long against
  appendix C's $w \le 0.09$, $l \le 1.0$.

#### Streamers larger than the fits

Above 0.075 m², the simulator's **clamp** holds the largest area's curve. Kidwell's streamers are
above it, so his drops test the clamp, and the evidence pulls two ways:

- The paper's trend says the clamp reads high. Its $C_D$ falls as the area grows. The two end
  curves at $\mathrm{AR} = 10$ imply $C_D \propto S^{-0.326}$. Extrapolated to Kidwell's 0.1032 m², that would give
  $C_D = 0.117$ where the clamp gives 0.130. The steeper inner pair, $S^{-0.53}$, would give 0.110.
- The drop says it reads low. The drop itself implies a drag coefficient of 0.155, higher than any of them.
- The simulator holds the end curve rather than extrapolating, because that is the
  closer of the two to the one free-drop measurement in hand. It says so here rather than claiming
  the trend.
- Two caveats apply. That rests on a single point, at one aspect ratio, with a fabric nothing like
  the paper's cotton. And it holds partly because the correlation, measured with the leading edge
  clamped, is itself biased low, so two errors cancel.
- Nothing is measured anywhere near 0.225 m². That is the 1.5 m (4.9 ft) by 0.15 m (0.49 ft)
  streamer one of the simulator's tests flies on the clamp.

The simulator therefore defaults to `Filippone` and keeps `OpenRocket` for comparing with OpenRocket
([ADR-013][adr-013], streamer and tumble drag). A streamer flown past any range its correlation was
fitted over gets issue #1264's warning, naming the range and how far past it ([Its warnings](#its-warnings)).

### Tumble

A body with nothing deployed descends broadside, tumbling. `DeviceDrag::tumbling(&assembly)`
computes its drag area from the airframe by the OpenRocket technical documentation's §3.5
(printed pages 53 to 55, eqs. 3.98 and 3.99):

$$
C_D S = 1.42\, A_f + 0.56\, A_{\mathrm{bt}}
$$

- $A_{\mathrm{bt}}$ is the body's side profile area, the outer diameter integrated along the axis, $\int d\, \mathrm{d}x$.
  The simulator takes a tube's diameter times its length, and integrates each nose cone's and
  transition's own curve.
- $A_f$ is, for each fin set, **one** fin's planform area times an efficiency factor by fin count
  (Table 3.4). The factors are 0.50, 1.00, 1.50, 1.41, 1.81, 1.73, 1.90, 1.85 for 1 to 8 fins. It is a fit, not a
  model: four fins are 1.41 of one fin, not 2, and it is not monotonic. More than eight fins is
  refused.
- Tube fins are refused: the model has no factor for them.
- A [pod](../glossary.md#pod)'s tubes and fins count as the airframe's do, once per pod. The
  documentation's model has no term for pods, nor for one part shading another from the air. So a
  rocket with pods tumbles at a drag area the fit was never checked on.
- The documentation notes 0.56 is half a circular cylinder's 1.12 in crossflow (air flowing across
  it, side-on). It calls that expected of a cylinder falling at a random angle. It also notes that
  1.42 is "similar to that of a flat plate 1.17 or an open hemispherical cup 1.42". Those come from
  Hoerner's *Fluid-Dynamic Drag* (1965), which is copyrighted with no legal free copy. NASA TN D-540
  and TR R-474 carry the same numbers and are free (`docs/research/streamer-and-tumble-drag.md`).
- Until [M1.11b](../decisions-and-roadmap.md#m1-11b) the simulator took each component's **end**
  diameters, which under-counts a curved nose. For Valetudo's tangent ogive that was 0.0111 m²
  against the true 0.0148 m², 25% low on the nose. Integrating the curve brought Valetudo's
  tumbling speed from 36.77 to 36.38 m/s (120.6 to 119.4 ft/s, [ADR-086][adr-086], ejection impulse and tumbling
  pieces).

**How well it does.** The documentation says its fit predicts its own five drop-test models within
3 to 14%. The simulator does not reproduce that. Table 3.3 (printed page 54) gives five models,
22 m (72 ft) and $\rho$ = 1.31 kg/m³. The descent rate $v_0$ is read from video to ±0.3 m/s
(0.98 ft/s). Replaying Table 3.3 through the simulator's reading of the model
(`the_tumble_model_against_its_own_drop_tests`) gives:

| model | fins | measured | HPR Sim, m/s |
|---|---|--:|--:|
| #1 | 3 | 5.6 m/s (18 ft/s) | 5.27 (−5.8%) |
| #2 | 4 | 6.3 m/s (21 ft/s) | 5.96 (−5.4%) |
| #3 | 3 | 6.6 m/s (22 ft/s) | 6.13 (−7.2%) |
| #4 | none | 5.4 m/s (18 ft/s) | 6.43 (**+19.0%**) |
| #5 | fins only | 5.0 m/s (16 ft/s) | 4.50 (−10.0%) |

So HPR Sim's speed is −10 to +19% off the drop tests. The finless tube is the outlier: it wants a body drag coefficient
near 0.79 where the model prints 0.56.

The text pins neither the body-profile nor the fin-area convention (exactly which areas to
measure). So either the simulator reads the areas differently from whoever fitted the constants, or
the claim is not reproducible. The table above is what the simulator can demonstrate, so it is what
the simulator states.

**Where it stops being true.** The fit covers 44 to 103 mm (1.7 to 4.1 in) bodies of 6.8 to 160 g,
2.3 to 2.8 times as long as they are wide (the lengths over diameters of Table 3.3, above). They descend at
5.0 to 6.6 m/s (16 to 22 ft/s). A high-power booster is far outside it in speed and in length: Valetudo
tumbling comes out at 36.4 m/s (119 ft/s), and high-power boosters run about 5 to 20
diameters long.

- **Length.** A long cylinder across the air drags more for its side area than a short one. NASA TN
  D-540's Fig. 5 (printed p. 13, a circular cylinder at a Reynolds number of 88,000) measured a drag
  coefficient of about 0.71 at 2.5 diameters long, 0.82 at 10 and 0.92 at 20. Speeds below are
  against the prediction; on the true speed, as the drop-test table above measures, the prediction
  is fast by more.
  - Tumbling, at the fit's ratio of tumbling to broadside drag, the body's drag coefficient of 0.56
    reads 13% under what those measurements give at 10 diameters, and 23% under at 20. A finless
    tube then falls 7 to 12% slower than predicted: the predicted speed differs from the true one
    by 7.5 to 14%.
  - Falling flat, broadside, the body's drag coefficient is the measured 0.82 to 0.92, against the
    fit's 0.56. A finless long tube then falls 17 to 22% slower than predicted, a speed that differs
    from the true one by 21 to 28%.
  - Tumbling or flat, the length alone makes the descent read fast and the drift short, the drift
    on the flattering side. Fins
    take a share of the drag that length doesn't change, so a finned rocket's error is smaller.
- **The drag crisis.** A cylinder's crossflow drag coefficient holds near 1.2 up to a
  [Reynolds number](../glossary.md#reynolds-number) of about 200,000, then falls to a low of about 0.15 to 0.30, the drop
  coming near 350,000 to 400,000. That fall is the [drag crisis](../glossary.md#drag-crisis) (Jorgensen, NASA TR R-474,
  1977: page 15 and Fig. 2 on page 76, as printed on the pages, not the PDF's numbering). A 100 mm
  (3.9 in) body reaches its start at about 30 m/s (98 ft/s). Valetudo's 80 mm (3.1 in) at 36.4 m/s
  (119 ft/s) in sea-level air is at about 200,000: at the start of the fall, not past it.
- Past the crisis a body that size would fall faster than the simulator says. At its start the
  drag has barely begun to fall, and the length effect pushes the other way. So there the real body
  may fall faster or slower: which way the simulator errs is not known.
- The simulator models neither effect, and nothing in the pinned sources sizes them together.

**A piece on its own.** `DeviceDrag::tumbling(&assembly)` covers the whole airframe, and
`DeviceDrag::tumbling_stages(&assembly, (first, last))` a run of whole stages.
`Simulation::tumbling_piece(k)` is for an ejected piece that is part of a stage. It sums the same
model over piece $k$'s own body components and fins ([Ejected pieces](#ejected-pieces)). A payload is refused: it has no
tube or fin of its own. A nose cone tumbling on its own is outside the fit, which was made on
whole rockets. Its speed is the model's, not a measured one.

A tumbling body is a device like any other: give it a trigger, and it starts at that moment.
The simulator does not decide by itself when a rocket tumbles. Nothing citable says when a stage
becomes unstable enough (the same documentation declines to model the analogous streamer regime).

## Deployment and descent

When a device fires, how a canopy fills, and the descent.

### Triggers, lag and release

A device's charge fires at its `Trigger`:

- `Apogee`: when the center of mass is descending. The simulator's apogee
  [event](../glossary.md#event) fires it the instant the height rate crosses zero. A real
  altimeter fires its apogee charge before or after the peak, by a time that depends on its make.
  Put that time in the device's `lag_s`, below.
  - A flight that *starts* in mid-air, already past its apogee, has no crossing to find, so the
    charge fires at its first step. RocketPy's own apogee trigger does the same: it fires whenever
    the vertical velocity is negative (`parachute.py:368-376`).
  - Such a flight starts from
    [`Simulation::run_free`](../api/hpr_sim/flight/struct.Simulation.html#method.run_free), as the
    comparison with RocketPy [below](#against-rocketpy) does, and as staging and flight-data replay
    will.
  - The charge fires once, at whichever of the two comes first.
- `Altitude { height_above_ground_m }`: the first time the center of mass is **descending** and at
  or below that height above the launch site. This is an altimeter's main setting. A rocket whose
  apogee is already below the setting fires at apogee, because no crossing follows. That is
  RocketPy's numeric trigger: vertical velocity negative and height below the setting
  (`parachute.py:354-364`). After the flight's recorded apogee the rocket counts as descending
  even if its center of mass rises for a moment. It can rise when a part is let go there
  ([Released mass](released-mass.md#what-happens-at-the-release)). Without a release that is
  the same rule.
  - The height is the center of mass's true height. An altimeter reads its height above the pad
    from the air's pressure, by the standard atmosphere
    ([its main setting](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-deploy-logic.md#3-main-altitude-and-its-ground-reference)).
    So on a day off the standard, the altimeter fires the main at another true height.
  - By the [hypsometric equation](../glossary.md#hypsometric-equation) the true height goes as the
    air's temperature. From a sea-level pad, a 150 m (492 ft) setting fires at 139.6 m (458 ft) on a
    day 20 K colder than the standard and at 160.4 m (526 ft) on one 20 K warmer.
  - HPR Sim opens the main at a true height of 150 m (492 ft) on either day, with `--temperature`
    or `--weather` too. On a cold day the real main opens lower than the flight shows, so its time
    under the main and its drift are shorter. On a warm day it opens higher, and both are longer.
  - From a pad higher up, the ratio is to the standard atmosphere's temperature at the pad's height.
- `Time { time_s }`: a time on the flight's clock, which starts at launch, as the first motor
  lights, a little before [liftoff](../glossary.md#liftoff). An altimeter doesn't see the motor
  light, so its timer counts from its own launch detection, which comes later. The Raven's
  timer counts "the elapsed time from liftoff detection"
  ([its manual](https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/raven_users_manual_2014may20.pdf),
  2014, PDF p. 9). That detection "may occur a fraction of a second after 1st motion". So a
  charge given an altimeter's timer setting fires earlier here than in flight, by the time from
  ignition to that detection. For a timer set past apogee, the simulated canopy then opens slower
  than the real one, the side that flatters it.
- `MotorDelay { motor }`: that motor's [ejection charge](../glossary.md#ejection-delay). It fires
  its delay after its burn ends, where the thrust falls past a threshold, 5% of its peak, and never before its
  burnout ([Delays](motor.md#delays)). The motor must have a delay in seconds; a plugged motor or
  one with no delay set is refused.
- `Burnout { motor, delay_s }`: a given delay after that motor's burnout, whatever its ejection
  delay; a stage separation timed from the booster's burnout, say
  ([Staging](staging.md#powered-separation)). A motor that never lights fires neither this nor
  `MotorDelay`.
- A motor's charge with nothing set to it isn't flown at all. `hpr sim` notes it in a `.ork`
  file's flight ([a motor's charge set to nothing](#a-motors-charge-set-to-nothing)).

Charges are only checked in free flight and during the descent. So a `Time` or `MotorDelay`
trigger whose time passes while the rocket is still on the pad or the rail fires at
[rail exit](../glossary.md#rail-exit-and-rail-exit-velocity). That's a device's charge. A separation or
an ejection that comes on the pad or the rail is refused instead: the flight ends with an error
([Staging](staging.md#using-it-today)).

`lag_s` seconds after the trigger the device **deploys** (line stretch, where the lines pull taut)
and starts to fill. The first deployment of a flight switches it to the descent phase. The lag
is 0 unless it's set. A device read from an OpenRocket file takes the file's delay after its
event ([From an OpenRocket file](#from-an-openrocket-file)). One timed from launch holds its
delay in its time instead.

An altimeter's own timing belongs in the lag too. A research note timed public and private logs
against the peak of each one's own barometric trace
([when altimeters fire the drogue](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/apogee-fire-latency-in-logs.md)).
It gives each make's flight count and spread. The RRC3's, the Eggtimer's and the Raven's figures
come mostly or only from private logs, and Altus Metrum's mostly from one team's flights. At the median,
the apogee charge fires:

- 0.21 to 0.29 s before the peak on PerfectFlite's StratoLoggers;
- at the peak, to about a tenth of a second, on the RRC3 and on Altus Metrum's barometer-only and
  IMU boards;
- about 0.9 s after it on the Eggtimer, plus any delay typed into it;
- about 0.9 s after it on the Raven at its 2014 manual's defaults. On flights past Mach 1 the
  latest fired about 7 s after it;
- 0.50 and 0.85 s after it on the Blue Raven, in two sets of logs. Below Mach 1 the latest fired
  about 4 s after it, and one flight past Mach 1 more than 10 s after. Some of that is perhaps
  delays typed into it, which its log doesn't record.

So with no lag, an Eggtimer's, a Raven's or a Blue Raven's device opens 0.5 to 0.9 s too early
here at the median. On the latest flights it opens seconds too early. Falling from the peak, a
rocket gains up to about 9 m/s (29 ft/s) of descent speed in 0.9 s. After 4 s of fall it has up
to about 39 m/s (128 ft/s). That's g·t with drag left out, so it bounds the gain from above.

The simulated descent speed at deployment then reads low. On a rocket that tops out slowly, its
airspeed and opening load read low with it: the side that flatters the canopy and the harness.

Add the altimeter's latency to the device's lag, on top of any delay typed into the altimeter.
[`hpr mc --deployment-lag-sd`](../cli.md#the-options) then spreads the lag about that value. A
draw below zero becomes zero, so a lag near zero spreads mostly later. The lag can't be negative,
so a StratoLogger's charge comes about 0.25 s late here. The real one fires while the rocket
still climbs at about 2.5 m/s (8.2 ft/s). So it opens a little faster, by about that at most.

A device can name another whose opening **releases** it (`released_by`), which is how a drogue is
cut away under a main:

- The release waits until the releasing device is fully open, not its line stretch. Cutting the
  drogue at line stretch would leave the rocket under an empty canopy. The drag area would collapse
  and the descent speed up. That was found in review. Before the fix it measured 0.45 m² → 0.02 m²
  and 18.3 to 22.0 m/s (60.0 to 72.2 ft/s).
- A released device contributes nothing from its release.
- One released before its own charge fires never deploys at all: its `Trigger` is recorded and
  no `Deployment` follows.

Events, in the order a two-device flight records them: `Apogee`, `Trigger(drogue)`,
`Deployment(drogue)`, `Trigger(main)`, `Deployment(main)`, `Release(drogue)` (at the end of the
main's filling), `GroundHit`.

Trigger times known before the flight (a time, or a motor delay) are
[stop times](../glossary.md#stop-time), and so is every deployment and end of filling. So no
integration step straddles a change in the drag area. A canopy that fills over a distance has more on the
way, each measuring how far it has moved: 32 or so, and more for a large canopy on a light load.

### Inflation

A canopy doesn't reach its full drag area at line stretch: it grows over a filling time. Each
device that has deployed and is not released contributes

$$
\begin{aligned}
(C_D S)(t) &= (C_D S)_0 \\
&\quad \cdot \min\left(1, \frac{t - t_d}{t_f}\right)^j
\end{aligned}
$$

with $(C_D S)_0$ its full drag area, $t_d$ its deployment, $t_f$ its filling time and $j$ its growth
exponent. The open devices' drag area at time $t$ is the sum of these.

The exponent sets the shape of the growth:

- $j = 1$ is linear growth (Knacke's ribbon and ringslot canopies);
- $j = 2$ is the growth of solid cloth (Pflanz, Figure 5-51), $(t/t_f)^2$: slow at first, fast at
  the end.

`Inflation` chooses $t_f$:

- `Instant` (the default): $t_f = 0$, the full drag area at line stretch. This is RocketPy's model.
  For a deployment well above the canopy's terminal speed it gives the simulator's highest opening
  load. Near terminal speed, as at apogee, a filling time can give a higher one, because the rocket
  speeds up while the canopy fills.
- `FillingTime { time_s, exponent }`: a filling time fixed in advance.
- `FillConstant { constant, exponent }`: Knacke's filling distance, below. `hpr sim`, an OpenRocket
  file's flight and the Python package fly `Instant`; this law is the Rust library's.

#### Filling over a distance

Knacke's rule is a distance: "parachutes should open within a fixed distance", $s_f = n D_p$ (printed
page 5-42), with $D_p$ the inflated canopy's diameter. He turns it into a time by the speed $v$ at line
stretch, $t_f = n D_0/v$ (printed page 5-43), and gives $n$ for that form. The fill constant $n$ is
from Table 5-6's **unreefed** column (printed page 5-44): 8 for a flat circular canopy.

The time holds where the canopy only slows down as it fills. Near rest it doesn't. At an apogee in still
air the airspeed is almost nothing, so $n D_0/v$ runs to many seconds, while the falling rocket soon covers
the distance. So the simulator's canopy is full at whichever comes first: $t_f$ after line stretch, or once
it has moved $n D_0$ through the air. With $s$ the distance it has moved and $f$ the larger share, its drag area is

$$
\begin{aligned}
f(t) &= \max\left(\frac{t - t_d}{t_f}, \frac{s}{n D_0}\right) \\
(C_D S)(t) &= (C_D S)_0 \\
&\quad \cdot \min\left(1, f(t)\right)^j
\end{aligned}
$$

- **From rest**, $t_f$ is infinite and the distance alone fills the canopy.
- **Fast**, $t_f$ comes first. A falling rocket still speeds up as the canopy starts to fill, so the
  distance can lead early on, and the peak load reads a little under Knacke's time law.
- **Slow**, the peak load reads further under his time law, and further again for a heavier rocket. His
  time let the rocket speed up before the canopy filled.
- **The larger of the two is the simulator's choice**, not Knacke's. The distance alone would fill a
  canopy that slows down later than his time does, so it would read a fast opening's peak load lower:
  the side that flatters a harness.

A low peak load is the side that flatters a harness. Tests hold how far under his time law it reads, on these
canopies and weights alone, straight down unless the table says level:

| a flat circular canopy | the rocket | its airspeed as it opens | the most its peak load reads under, rounded |
|--:|--:|--:|--:|
| 1.5 m (4.9 ft) | 8.3 kg (18.3 lb) | 20 to 60 m/s (66 to 197 ft/s) | 3% under |
| 2.5 m (8.2 ft) | 8.3 kg (18.3 lb) | 20 to 60 m/s (66 to 197 ft/s) | 4% under |
| 1.5 m (4.9 ft) | 8.3 kg (18.3 lb) | 1 to 15 m/s (3.3 to 49 ft/s) | 5% under, and 14% moving level |
| 1.5 m (4.9 ft) | 12 kg (26 lb) | 1 to 15 m/s (3.3 to 49 ft/s) | 22% under, and 28% moving level |

A worked example: a flat circular canopy 1.5 m (4.9 ft) across has $n D_0$ = 12 m (39 ft). Let it open
moving level at 1 m/s (3.3 ft/s) under an 8.3 kg (18.3 lb) rocket at sea level. Knacke's time would be
12 s. In it the rocket falls 216 m (709 ft), reaching 29.3 m/s (96 ft/s) before the canopy holds it.
Filled over the distance it is full after 1.6 s, 11.8 m (39 ft) lower, and never passes 11.7 m/s (38 ft/s).

A separate integration, written for the test, checks the fill, from rest to 60 m/s (197 ft/s), falling, climbing and in
wind. The flight matches its time to full within 0.00002 s and its height lost within 0.3 mm
(0.01 in). No flight's log has been compared with the law at an apogee.

#### The fill constant at hobby speeds

Knacke states the linear form only "in the medium-velocity range of about 150 to 500 ft/s"
(45.7 to 152.4 m/s (150 to 500 ft/s); `Inflation::FILL_CONSTANT_RANGE_M_S`). A hobby main is slower:

- A main opening at 20 to 30 m/s (66 to 98 ft/s) is **below** that range.
- There, his alternative for solid flat circular canopies is $t_f = n D_0/v^{0.85}$ with $n = 4.0$.
  It is a dimensional form (feet and ft/s) that cannot be used in SI as printed, so the simulator
  does not use it.
- So outside the range the filling time, and with it the peak load the simulator reports, is an
  extrapolation. At 25 m/s (82 ft/s) the linear form gives a 2.5 m (8.2 ft) main $t_f = 0.8\,\mathrm{s}$. That comes from a correlation
  fitted at 1.8 to 6.1 times that speed.

#### The opening load

The simulator's drag area rises to the steady value and stays there. Knacke writes the opening force
as $F = (C_D S)\, q\, C_x X_1$ (printed page 5-50), with $q$ the
[dynamic pressure](../glossary.md#dynamic-pressure) at line stretch. Its two factors fare
differently in the simulator:

- The overshoot, $C_x$, is left out. Knacke's measured drag area **overshoots** the steady
  value by 10 to 80% near the end of filling (Figure 5-40, printed page 5-47). His infinite-mass
  opening-force coefficient is $C_x = 1.7$ for a flat circular canopy; the simulator's is 1 in every
  mode.
- The slowing, $X_1$, depends on the mode. $X_1$ allows for the rocket slowing while the canopy
  fills. It is 1 at infinite mass (a load too heavy to slow). It is as low as 0.02 for a
  final-descent parachute with a low canopy loading (little weight for the canopy's size).
  - With a filling time (`FillingTime` or `FillConstant`), the simulator already includes the
    slowing. It integrates the rocket's deceleration while the drag area grows. That is Pflanz's
    method done step by step, without the overshoot. Don't apply $X_1$ on top of the simulator's
    peak, or the slowing is counted twice and the load reads low.
  - Opening at once (`Instant`, the default), there is no slowing: the peak is Knacke's
    infinite-mass case with $C_x = 1$.

So the peak load the simulator reports is **no safe bound** on the real one, in either direction:

- With a filling time, the missing overshoot alone can only raise the real peak. The growth
  law and the filling time, extrapolated at hobby speeds, can move it either way.
- Opening at once, the simulator applies the full drag area at line stretch: the infinite-mass
  case. A big main on a light rocket can therefore see far less than the simulator's instant peak.
- For scale, take the 1.5 m (4.9 ft) flat circular canopy deployed at 60 m/s (197 ft/s) in
  [Verification](#verification). It peaks at 1.6 kN filling and 3.0 kN opening instantly. Knacke's
  infinite-mass $C_x = 1.7$ on the same dynamic pressure would be 5.1 kN.

The flight's opening shock, `max_descent_acceleration_m_s2`, is the largest of this load over the
mass. After a [separation](../glossary.md#separation) with nothing left to burn, the part that
keeps the nose flies on as a point mass (body 0), and its own devices' load counts too: their
drag alone over its mass, $\tfrac{1}{2}\rho\,(C_D S)\,|\mathbf{v}-\mathbf{w}|^2/m$ ($\rho$ the
air's density, $\mathbf{v}$ the part's velocity, $\mathbf{w}$ the wind's), with no airframe
drag, whether they open before the split or after. The part dropped aft is never counted in
the flight's figure: its devices act only once it flies on its own. Two tests pin the nose
part's load: at
$q\,(C_D S)/m$ to 1e-9 at an instant opening
(`the_part_that_keeps_the_nose_has_its_own_opening_shock`), and, under a canopy filling in a
crosswind, at the top of the load inside a step, which the step's start, middle and end alone
read low (`the_nose_parts_shock_tops_inside_a_step_under_a_filling_canopy`). An
[ejection](../glossary.md#ejection) that parts the stack, or the part that keeps the nose, ends
the count: from its charge on, neither the piece ahead of the parted joint (a nose cone pushed
off is the nose cone alone), which is body 0 from then on, nor the pieces behind it count. An
ejection in the part dropped aft, after the split, leaves the flight's figure as it was: a test
flies one, and the figure is the same to the last bit with that charge and without
(`an_ejection_in_the_part_dropped_aft_leaves_the_flights_shock_alone`).

Each separated body has its own opening shock too, in `body_max_descent_acceleration_m_s2`,
in m/s²: at most one entry for each body, under the body's number. It is the largest drag of
that body's own open devices over its mass, by the same formula, over its whole flight as a
point mass. So the part dropped aft has one, and so has each piece an ejection makes. A
canopy's steady fall reads 1 g here too. Read it with these in mind:

- **A body that lets a piece go keeps its number.** Its figure is the larger of the one before
  the charge and the one after, each over the mass the body had at that instant. A device that
  is already open stays with the piece it is on. A nose cone pushed off under its own canopy is
  far lighter than the part it left, so it reads far higher. That is why body 0's own figure
  can be larger than the flight's, which stops counting body 0 at such a charge.
- **A [tumble](../glossary.md#tumble-recovery) counts as a device.** A part that tumbles from a
  fast split reads the tumble's drag over its mass at the split. That can be above its canopy's
  opening later, and then the canopy's own opening is not given. The tumble's drag was fitted
  to bodies falling at 5.0 to 6.6 m/s (16 to 22 ft/s) ([Tumble](#tumble)). A fast split is far
  outside that fit, so the figure there is no bound either way.
- **A canopy that opens after a tumble likely reads low.** The tumble slows the part more than
  a real booster slows: a real one flies nose-first for a while (issue
  [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)). So a canopy that opens
  on a timer or at a height on the way down opens at a lower speed in the simulator than it
  would in the air, and its load follows the speed squared.
- **A body with no device of its own ever open has no entry.** What a device did while the stack
  was whole is in the flight's figure only.

Four tests pin a body's own figure at $q\,(C_D S)/m$ to 1e-9 at an instant opening, over that
body's own mass:

- the part dropped aft at a separation
  (`the_part_that_keeps_the_nose_has_its_own_opening_shock`);
- the airframe behind a nose cone's joint, and the cone itself under its canopy and the drogue
  it kept (`the_nose_parts_shock_stops_counting_where_an_ejection_parts_it`);
- the two pieces of a dropped part that parts at a charge of its own
  (`an_ejection_in_the_part_dropped_aft_leaves_the_flights_shock_alone`);
- the nose cone of a rocket that pushes it off on the climb, with no separation
  (`a_nose_cone_ejected_before_apogee_leaves_the_summary_with_no_apogee_or_shock`, in
  `pieces.rs`).

**Against measured hobby openings.** Two sets of logs check the `Instant` peak, and they disagree
on its sign. No measured hobby opening has checked a filling time.

- Six public flights log a main opening at 500 Hz, all on Featherweight Blue Raven flight
  computers
  ([hobby main openings logged at 500 Hz](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-deployment-fast-logs.md)).
  Each logs the deceleration of the airframe section it rides in. That section's peak, as a mean
  over 50 ms, ran 0.49 to 2.65 times the `Instant` figure (a median of 1.26 times), above it on
  four. Over 200 ms it ran 0.16 to 1.05 times that figure.
- A longer mean smooths the peak away. The load cells below read over 5 ms, and over 10 ms the
  logs read higher still, so the 50 ms figures are the nearer to them.
- These factors are the project's own readings of those logs. One section's accelerometer is not
  the canopy's load, and its tumbling adds to the reading.
- Two load-cell flights of one 72 in (1.83 m) main measured 0.43 and 0.29 times the `Instant` figure
  ([canopy opening loads](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/canopy-opening-loads.md)). There `Instant` read 2.3 to 3.5
  times high.

So on four of the six logs the simulator's opening shock reads low: the side that flatters a
harness and its hardware. Every flight with a device other than a tumble prints issue
[#1038](https://github.com/nrdptel/fusionspace-eridanus/issues/1038) for this
([Its warnings](#its-warnings)).

**Don't size recovery hardware from the simulator's opening load.** Use a dedicated opening-load
method and the hardware's own ratings. Ludtke's law and Pflanz's $X_1$ reduction factor are
candidates for a later [milestone](../glossary.md#milestone).

### The descent

Once a device is open the rocket is a point mass: all of its mass at the center of mass, with no
rotation. In the [launch frame](../glossary.md#launch-frame-enu), the motion follows the equation
below. Here $m$ is the mass, $\mathbf{v}_{\mathrm{cg}}$ and $\mathbf{a}_{\mathrm{cg}}$ are the center of mass's
velocity and acceleration, and $\mathbf{w}$ is the wind. Also $\rho$ is the density at its height,
$\mathbf{g}$ is [normal gravity](../glossary.md#normal-gravity), $\mathbf{a}_{\mathrm{Coriolis}}$ is the
[Coriolis acceleration](../glossary.md#coriolis-acceleration) and $\mathbf{T}$ is the thrust:

$$
\begin{aligned}
m\, \mathbf{a}_{\mathrm{cg}} &= -\tfrac12 \rho\, (C_D S)(t)\, \lvert \mathbf{v}_{\mathrm{cg}} - \mathbf{w} \rvert \\
&\quad (\mathbf{v}_{\mathrm{cg}} - \mathbf{w}) \\
&\quad + m\, (\mathbf{g} + \mathbf{a}_{\mathrm{Coriolis}}) + \mathbf{T}
\end{aligned}
$$

- In code it is the free-flight equation. The simulator uses the translational equation of
  [Rigid-body flight](flight.md#equations-of-motion) with the body's rotation rate $\boldsymbol{\omega} = 0$ and the
  canopy drag in place of the airframe's aerodynamics. Two things carry over:
  - The terms for a still-burning motor: the center of mass moving inside the body as
    propellant burns ($-m\mathbf{r}'' - 2\dot{m}\mathbf{r}'$) and the exhaust jet's terms. That page sums them, with the
    forces, into $\mathbf{T}_{20}$. After [burnout](../glossary.md#burnout) every one of them is zero.
  - The point the integrator follows is still the nose tip $O$, not the center of mass. With no
    rotation and nothing burning the two move together, so the nose tip's acceleration $\mathbf{a}_O$
    equals $\mathbf{a}_{\mathrm{cg}}$ and the equation is the one above.
- No moment. The drag acts at the center of mass along the air's relative velocity, so it exerts
  no turning moment.
- The attitude freezes at deployment. The body rates are set to zero. The nose tip keeps its
  rigid offset from the center of mass, $\mathbf{r}_{\mathrm{cg}}$ (the center of mass's position from the nose tip, in
  body axes). As the rates go, the nose tip's velocity is shifted by $\boldsymbol{\omega} \times \mathbf{r}_{\mathrm{cg}}$ (turned from body
  axes into the launch frame). That way the center of mass keeps the velocity it had. Whatever stops the rotation acts through the lines and the canopy, inside the
  system, so it can't change the center of mass's momentum.
- The airframe's own drag is left out, as it is in RocketPy, the
  [oracle](../glossary.md#oracle) this is compared with. A rocket's attitude under a
  canopy, and so the area it presents, is not modeled. So the fall reads fast and the wind's
  drift short, the side that flatters a field's size. It matters for any drogue whose drag area
  is not many times the airframe's side area. In
  [what the airframe's own drag would add](#airframe-drag), a drogue at 2.5 times that area
  still moves the landing by a quarter. The tumble model
  ([M1.7b](../decisions-and-roadmap.md#m1-7b), streamers and tumble) is where a body's own drag
  belongs.
- The thrust $\mathbf{T}$ is kept, along the frozen axis. So a device that opens while a motor still
  burns (an off-nominal case) is not silently thrust-free. Its direction is wrong the moment the
  rocket would have swung under the canopy.
- The rest is shared. Gravity, the Coriolis force, the atmosphere and the wind are the same
  models the rest of the flight uses ([Rigid-body flight](flight.md)).
- [Added mass](../glossary.md#added-mass) is not modeled.
  - Knacke gives no closed-form apparent mass (printed page 5-40 says only that it is the enclosed
    volume times density times a form factor). RocketPy's $m_a = k_a \rho\, (2/3)\, \pi R^2 H$ has no
    citation in its code.
  - It is not small. The fixture records 5.6 kg for Calisto's main against a 16.2 kg rocket. It
    records 15.9 kg for NDRT's against a 20.8 kg one. Both are at the start height, and both grow
    with density as the rocket descends. The comparison below shows what leaving it out costs.

The equilibrium descent speed is Knacke's (printed page 5-128), and `recovery::terminal_speed_m_s`
computes it:

$$
v_e = \sqrt{\frac{2 m g}{\rho\, C_D S}}
$$

<a id="airframe-drag"></a>**What the airframe's own drag would add.** Without it the fall reads
fast and the wind's drift reads short. In the example below, Valetudo's landing under a 12 in
drogue moves from 95 m (312 ft) to
196 m (643 ft) downwind when the airframe hangs level. This is
a model with a stated high end, not a measurement: no logged descent has been compared with it
yet ([descent rates against the logs](../decisions-and-roadmap.md#m2-12) is where that belongs).

Knacke writes steady descent as the canopy's drag plus the load's, equal to the weight (§4.5.1,
printed page 4-14). He then drops the load's "in most cases". Kept, the equilibrium speed is on
the sum of the two drag areas. Call it $v_e'$, against $v_e$ on the canopy's alone. A steady fall
then takes longer by the ratio of the two speeds, the steady ratio, which
`recovery::descent_time_ratio` computes:

$$
\frac{v_e}{v_e'} = \sqrt{1 + \frac{(C_D S)_{\mathrm{airframe}}}{C_D S}}
$$

How much drag the airframe adds depends on how it hangs, and nothing here models that.

- Trailing nose down, it adds little.
- Hanging level, the high end taken is a long cylinder's drag across the air: 1.2 on its side
  area, its length times its largest diameter (Jorgensen, NASA TR R-474, 1977, printed page 15).
  The code names it `recovery::LEVEL_AIRFRAME_DRAG_COEFFICIENT`.
- That high end is no bound. A body of finite length sheds some of the drag around its ends
  (TR R-474's Fig. 4, printed page 77). Past the critical
  [Reynolds number](../glossary.md#reynolds-number), about 2e5 (printed page 15), a
  cylinder's drag across the air falls well below 1.2. Fins and pods lying across the air add
  their own, and they are left out.

**A worked example, flown.** Valetudo is 2.158 m (7.08 ft) long and 80.9 mm (3.19 in) across,
so its side area is 0.1746 m². It flies off a vertical 3 m (9.8 ft) rail in uniform sea-level
air, in a 6 m/s (13 mph) wind. It comes down under a drogue from apogee and a 1.5 m (4.9 ft)
main from 150 m (492 ft). Each drogue has a $C_D$ of 1.5 on its
[nominal area](../glossary.md#nominal-area). Each is flown three times. The first is alone, as
the descent flies it. The other two have the airframe's drag beside the drogue from its opening
on (`Device::airframe_beside`): half the high end, 0.105 m², then all of it, 0.209 m².

| Drogue (in) | Drag area (m²) | Time under it, alone (s) | Lands downwind, alone (m) | Lands downwind, with 0.105 m² (m) | Lands downwind, with 0.209 m² (m) | Steady time ratio, with 0.209 m² | Flown time ratio, with 0.209 m² |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 12 | 0.109 | 20.0 | 95 | 154 | 196 | 1.71 | 1.57 |
| 18 | 0.246 | 28.0 | 168 | 208 | 240 | 1.36 | 1.32 |
| 24 | 0.438 | 36.3 | 235 | 264 | 291 | 1.22 | 1.20 |

The landings are distances downwind of the pad. The ratios are of the time under the drogue: the
steady one from the equation, the flown one from the two flights.

- **From apogee, the fall takes a little less than the steady ratio times as long.** A fall from
  apogee starts near rest. In uniform air a fall from rest takes less than the steady ratio
  times as long, by the closed form of a fall under drag that grows with the speed squared. A
  stretch that starts faster than its own equilibrium speed, such as a drogue opened late in a
  fast fall, can take more than the steady ratio times as long.
- **The landing moves by more than the ratio.** A landing is the wind's drift less how far upwind
  the rocket got, and Valetudo reaches apogee flying into the wind. Under the 12 in drogue the
  flight with 0.209 m² lands at 61.5 s, against 48.7 s alone. The wind's 6 m/s (20 ft/s) for
  those 12.8 s is about 77 m (253 ft) of the 101 m (331 ft) move. The rest is the upwind coast after apogee, which more drag cuts
  short. So the size of the move comes from flying the flight again, not from scaling its drift.
- **A larger drogue is not clear of it.** The 24 in drogue's drag area is 2.5 times the airframe's
  side area, and the landing still moves by a quarter, from 235 m (771 ft) to 291 m (955 ft).
- **The landing can move the other way.** Off a leaning
  rail in calm air a rocket lands downrange of the pad, and more drag after apogee brings that
  landing nearer while the fall still takes longer.

**What `hpr sim` prints.** It finds the stretch of the descent with the least drag area open and
takes the steady ratio there at the high end. The line is a ratio of 1.1, which is an open drag
area of about 5.7 times the airframe's side area. At that ratio or more, it flies the flight again
with the airframe's drag beside the devices. The drag is added from the first opening, or from
apogee if that opening came on the way up. A note under the landing line then gives that
flight's landing ([The landing](../cli.md#the-landing) in the command-line guide). The second
landing is this one model's high end for the body, not a bound. Plan a field with room past
both landings, and let the range safety officer decide.

### Its warnings

`hpr sim`, `hpr mc`, `hpr compare`, `hpr fit` and Python's flights name seven known issues of the
descent and the motor wherever a flight meets them. #741, #1038, #1165 and #1264 give both signs;
#756's descent time and drift read short; #2133's landing speed reads low; #2073's thrust reads high unless its stand's pressure was
above standard sea level's
([ADR-435](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0435-design-files-read-as-openrocket-applies-them.md),
the nozzle's reference;
[ADR-431](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0431-m10-2b24-the-descents-drag-warnings.md), the descent's warnings, and
[ADR-432](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0432-m10-2b25-recovery-events.md), the opening shock's). A flight on a drag of its own
meets them too: the devices and the motor's thrust are no part of the drag's buildup. The parts
that come apart have their own: a booster's airframe left out
([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)), a part with nothing open
([#354](https://github.com/nrdptel/fusionspace-eridanus/issues/354)), a dropped part's flight
no log has checked ([#666](https://github.com/nrdptel/fusionspace-eridanus/issues/666)) and a
push's assumed direction ([#673](https://github.com/nrdptel/fusionspace-eridanus/issues/673)).
[Validation](../VALIDATION.md#the-separated-parts-warnings) gives each one's condition.

| issue | the condition | which way |
|---|---|---|
| [#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741) | a canopy, or a drag area given directly (as a `.ork` file's parachute flies), opens | on lines about as long as the canopy is wide, a main's descent time and drift read short; on lines 0.6 as long, at 20 to 22 ft/s, its landing energy reads low ([Drag area](#drag-area)) |
| [#756](https://github.com/nrdptel/fusionspace-eridanus/issues/756) | any device but a tumble opens | the descent time and drift read short, most under a drogue ([what the airframe's drag would add](#airframe-drag)) |
| [#1038](https://github.com/nrdptel/fusionspace-eridanus/issues/1038) | any device but a tumble opens | the opening shock, opening at once or over a filling time, may read low or high: low on four of six public 500 Hz logs of hobby mains, high on two load-cell flights ([Against measured hobby openings](#the-opening-load)) |
| [#1165](https://github.com/nrdptel/fusionspace-eridanus/issues/1165) | a streamer whose drag a correlation gives opens | a pleated streamer's descent time and drift read short; a rolled one's descent rate may read low |
| [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264) | a streamer opens past a range its correlation was fitted over ([Streamers](#streamers)), or a motor burns with no nozzle, or no test-stand pressure, given ([Thrust at altitude](motor.md#thrust-at-altitude)) | past a fit the descent may read either way; from a site above the motor's test stand the apogee and top speed read low, and the flutter margin high; from below it the rail-exit speed reads high, and the apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height |
| [#2073](https://github.com/nrdptel/fusionspace-eridanus/issues/2073) | a motor burns with a nozzle whose test-stand pressure is standard sea level's, 101,325 Pa: every `.ork` motor with a nozzle exit, and a design file's that gives that pressure ([Thrust at altitude](motor.md#thrust-at-altitude)) | from a stand in thinner air the thrust reads high. That flatters two numbers: the rail-exit speed reads high, and a fixed delay's deployment speed soon after apogee reads low. The apogee and top speed read high too, the safe side for a waiver and for flutter. Only a stand at a higher pressure than standard sea level's turns each around |
| [#2133](https://github.com/nrdptel/fusionspace-eridanus/issues/2133) | a device opens while an earlier one on its body is still open, as a main beside its drogue | their whole drag areas are added, so the descent rate and landing speed read low: the real fall is about 1% faster on a typical design, 0.5% to 2.7% by a research note's estimate, and 9.5% faster should a drogue a fifth of the main's drag area add nothing |

- A drag area given directly may be a streamer's with a stated drag coefficient. It then warns as a
  parachute, an over-warning.
- Nothing in a design says whether a streamer is pleated, and no motor file says where its curve
  was measured, so those warn wherever they may hold.
- #2073 looks at every motor of a flight in which a motor burned. A flight whose only such motor
  never lit, or lights in the air, still warns, and so does a design whose stand really was at
  sea-level pressure: over-warnings, toward trusting the numbers less.
- A streamer's speeds are those the flight's events see it fall at once it is open, to its release
  or its landing, on the stack and then on the part that lands with it. The fastest is checked
  against the top of its fit's speeds and the slowest against the bottom. Between events it can
  pass its fit's speeds unseen: high up, in thinner air, it falls faster than at the events below.

## Parts that come apart

A stage split and a piece let go at a joint.

### Separation

A `Separation` is a trigger and a stage boundary. At the trigger the stack comes apart into two
bodies:

- **body 0** keeps the nose: the stages from stage 0, at the nose, through the one `after_stage`
  names;
- **body 1** is the stages aft of the split.

Each body flies on as a point mass under the devices that name it (`Device::on_body`). The ascent
ends there: its `FlightResult` has `Termination::Separated`, a `Separation` event, and one
`BodyFlight` per body in `bodies`. The exception is a powered separation, where body 0 still has a
motor to burn. It flies on as a sustainer, and only body 1 descends here
([Staging](staging.md#powered-separation)).

This section describes the unpowered case, and the booster's descent after a powered one.

**What happens at a separation:**

- Each body is its own stages and their motors. `body_mass_properties` sums the stages'
  `MassProperties` and the motors mounted in them. So the bodies' masses add to the whole rocket's
  at that instant, which is a test.
- Nothing pushes the bodies apart. Each body starts at its **own** center of mass, with the
  velocity that point already had. That is the nose tip's velocity plus the rotation's share,
  $\mathbf{v}_O + \boldsymbol{\omega} \times \mathbf{r}_{\mathrm{cg}}$, in the launch frame. So the bodies' **linear** momenta add to the stack's,
  which is a test.
- Their spin is dropped. Each body's center keeps moving round the stack's as it was, but each
  body's spin about its own center is lost. So angular momentum is not conserved. In the test,
  spinning at 0.6 rad/s, the separation loses angular momentum and energy.
- Only body 0's devices act before the separation. A device meant for another body has a drag
  area computed for that body (a booster's tumbling area, say). That is not a model of the whole
  stack, so the device waits for its body. With no separation every device is body 0's.
- Each body finds its own apogee, whatever its devices are triggered by. The ascent ends at
  the separation, so this is the only place a staged flight can record a peak. Without it a
  body separated while climbing would never fire an apogee charge (found in review, now a test).
- The bodies descend independently, each with the same point-mass equations as the descent
  phase, less the thrust:

  $$
  \begin{aligned}
  m\, \mathbf{a} &= -\tfrac12 \rho\, (C_D S)(t)\, \lvert \mathbf{v} - \mathbf{w} \rvert \\
  &\quad (\mathbf{v} - \mathbf{w}) \\
  &\quad + m\, (\mathbf{g} + \mathbf{a}_{\mathrm{Coriolis}})
  \end{aligned}
  $$

  They share
  the flight's devices and their progress, so a canopy that opened before the separation stays open
  on whichever body carries it.
- Bodies are not watched by the `Observer`: their events and samples are in their `BodyFlight`.

**Limits:**

- No push at a separation, and no [tip-off](../glossary.md#tip-off). A separation's charge or
  spring adds no impulse (an ejection's can: see [Ejected pieces](#ejected-pieces)), and the
  tumbling a tip-off would start is not modeled.
- A body must start above the ground, as a free flight must. The ground event is a falling
  crossing. So a body that started below the site would go on integrating underground until the
  flight's time limit.
- Every body must carry a device, and it must open. The descent has no airframe drag (the
  descent-phase decision, [ADR-012][adr-012]), so a body with nothing open would fall as if in a
  vacuum. A flight whose bodies are not all covered is refused when it is set up. A body that
  reaches the ground without a single deployment (a timer set after that body lands, say) is a
  flight-time error. It is an error rather than a landing at the speed of a fall with no drag. Both
  were found in review. A device on a body that nothing makes is refused when the flight starts,
  since an ejection given later could still make it.
- A body coasts with no drag at all until its first device opens. That is the same omission
  as the descent phase's, and it hurts more here. A 0.55 kg forward body separates at 2 km (1.2 mi)
  and waits for a 300 m (984 ft) main. It arrives at **168 m/s (551 ft/s)** where an airframe would
  have held it near 60 to 70. So its deployment speed, and any opening load taken from it, read
  high there. A part split off climbing whose device opens near the top of its drag-free climb
  is the other way round. A part ejected climbing at 30 m/s (98 ft/s), its device 3 s later, opens
  drag-free at $30 - 9.81 \times 3 = 0.6\,\mathrm{m/s}$ (2 ft/s), just short of its top. If its
  airframe's drag is large for its mass (a light nose cone, not a heavy payload), it would have
  topped out sooner and be falling by then, faster, so its opening speed and load read low. Give a
  body a device that
  opens at once (`DeviceDrag::tumbling_stages` over its own stages is the cited way) if the coast
  matters. After a powered separation the simulator requires it
  ([Staging](staging.md#powered-separation)). A spent booster's device is usually
  `DeviceDrag::tumbling_stages(&assembly, its stages)`, which is §3.5's model over that body's own
  components rather than the whole stack's.
- The aft body's motors must have burned out, because a body's mass is held constant through
  its descent. A trigger that fires while one burns is an error, not a silent approximation. It is
  raised before the flight when its time is known, and in flight otherwise. A release across the separation is
  refused too: a line cuts a device on its own body. A forward body with a motor still to burn
  flies on as a sustainer ([Staging](staging.md)).

### Ejected pieces

An ejection lets a piece of the airframe go at a joint of your choosing, not only at a stage
boundary. The piece can be a nose cone pushed off its airframe, a body section, or a payload carried inside. Each
piece then comes down on its own, under its own parachute or tumbling, and lands somewhere of its
own. The charge can push the pieces apart. This is new with
[M1.11a](../decisions-and-roadmap.md#m1-11a) and [M1.11b](../decisions-and-roadmap.md#m1-11b).
It is checked against exact answers only: no other simulator or real flight has been compared
with it yet.

A few words first:

- A **body component** is one of the parts the airframe is made of, nose to tail: the nose cone,
  a body tube, a transition. An **internal component** sits inside one: a parachute, an
  altimeter bay, a mass. Each has an `id` in the design file.
- A **joint** is where two body components meet.
- A **piece** is a part of the airframe that can come away: the part between two joints that can
  part, or a payload.
- A **body** is whatever flies as one: the pieces still joined together.

**How you give one.** An `Ejection` is a trigger and a place where the airframe parts. The
triggers are the same kinds a parachute has (apogee, a height, a time, a motor's delay):

- `Ejection::aft_of(trigger, "nose")` parts the airframe at the joint just aft of the body
  component with that id. The side toward the nose keeps its body number. The new piece is the
  side aft of the joint. It runs back to the next joint you have also given an ejection or a
  separation for, or to the tail. So ejecting a nose cone is written as parting the joint aft of
  it. The nose cone keeps body 0, and the airframe behind it becomes the new body.
- `Ejection::payload(trigger, "payload")` lets an internal component, and everything inside it,
  out of the piece that carries it. It must be inside the airframe, and not inside another
  payload.

Pieces tied together by a shock cord fly as one. So a nose cone on a shock cord is not an
ejection at all. Leave it out, and the rocket comes down in one piece.

**Which body is which.** A body takes the number of the piece nearest the nose among those still
joined, and a payload flying alone takes its own:

| What makes the piece | Its body number |
|---|---|
| The nose's side of the airframe | 0 |
| A separation, if the flight has one: the stages aft of it | 1 |
| Each ejection, in the order you give them | 1, 2, … in order; after 1 if the flight has a separation (2, 3, …) |

Each body needs a device that names it (`Device::on_body`). A flight whose bodies are not all
covered is refused when you give the ejections. A device on a body that nothing makes is refused
when the flight starts, since a separation given later could still make it. `run` returns an
error naming that body.

**When devices act.** Only body 0's devices act before the airframe first comes apart. After
that, a device acts only once its own body flies on its own. So a parachute on the nose cone
(body 0) triggered at apogee fires and opens in the same step as the nose cone leaves. It is
logged in the flight's own events, as the example below shows, and its drag acts on the nose cone
alone from then on. A device on a piece that
hasn't left yet waits for it, even if its trigger has come. Give a piece a trigger that follows
its ejection. Suppose a drogue is on the airframe and the nose cone is only ejected at 300 m (984 ft). The
whole rocket would fall from apogee to 300 m (984 ft) with nothing open.

**The flight's apogee.** The summary's `apogee` is reached in one piece, by the whole rocket or,
after a separation, by the whole part that keeps the nose:

- An ejection at the rocket's apogee, or after it, keeps that apogee.
- An ejection that parts the rocket while it still climbs leaves the summary with no apogee
  (`None`). From the charge on, body 0 is only what the charge leaves at the nose: the piece
  ahead of the parted joint (a nose cone pushed off is the nose cone alone), or the airframe
  without a payload it let out. The height that lighter body coasts to is not the rocket's.
- After a [separation](../glossary.md#separation) with nothing left to burn, the flight's apogee
  is the apogee of the part that keeps the nose (body 0). The same rule holds for that part: if it
  lets a piece go before the part's apogee, the summary has none. A test parts it 5 s after the
  split, still climbing at over 30 m/s (98 ft/s). The nose cone then tops out more than 50 m
  (164 ft) below where the whole part coasts to, and the summary gives no apogee
  (`a_nose_cone_ejected_on_the_climb_after_a_split_leaves_the_summary_no_apogee`). With the
  charge at the part's apogee, or 3 s after it, the summary keeps the whole part's apogee.

A body that climbs after its parting has its own apogee in its events (`BodyFlight::event`),
whatever the summary gives.

**What happens at each parting:**

- When the airframe first comes apart, each body starts at its own center of mass. Its velocity is
  the one that point had, $\mathbf{v}_O + \boldsymbol{\omega} \times \mathbf{r}_{\mathrm{cg}}$ (defined under [Separation](#separation)), as at a
  separation, plus the charge's push below. The linear momenta add to the stack's, which is a
  test.
- When a body parts again on the way down, it is already a point mass with no attitude. There is
  nothing to place its pieces by. Both pieces start at the body's position and velocity,
  plus the push, and its mass steps down by the piece that left. Their true starting points could
  be up to a rocket's length apart, which is small against a descent of hundreds of meters. That
  body's event for the parting records its state just before (`BodyEvent::sample`) and just after
  (`BodyEvent::after`): its lower mass, and its pushed velocity.
- Each piece's mass is its own components'. A stage that stays in one piece is counted by its
  own mass, overrides and all. A stage that parts is counted component by component. An override
  that doesn't say how its mass divides is refused rather than guessed. That means a stage's mass
  override, or a component's override that covers what it holds. OpenRocket designs often
  override a stage's mass, and such a stage can't be parted. The pieces' masses add to the
  rocket's to 1e-12, which is a test.
- Every motor must have burned out by the time an ejection fires, because every body is a
  point mass of constant mass from then on. An ejection known to come earlier is refused when it is
  given, and one that fires early in flight is an error then.

**The push of the charge.** An ejection charge or spring pushes the two sides of the joint apart.
Give it as an impulse $J$: the push summed over its short duration, in newton-seconds, as a
motor's [total impulse](../glossary.md#total-impulse) is. For example,
`Ejection::aft_of(Trigger::Apogee, "nose").with_impulse(1.0)`. Without one there is no push. The
simulator doesn't work $J$ out from a charge's size. As a rough guide, $J \approx m v$ for the speed $v$
you expect a piece of mass $m$ to leave at. So 1 N·s puts 15.9 m/s (52 ft/s) on the example's 63 g nose cone.
The push is equal and opposite:

- The side forward of the joint gets $+J$ toward the nose, and the side aft of it $-J$. A payload
  leaves forward, out of its host, as it does when the nose cone comes off first.
- Each side's velocity changes by $J/m$, for its own mass $m$, so the light side moves most. One
  newton-second is 4 m/s (13 ft/s) on a 250 g payload, and 1.8 m/s (5.9 ft/s) on the 556 g airframe it leaves.
- The momenta still add up exactly, which is a test.
- Which way is "toward the nose"? While the airframe flies whole with nothing open, it is
  its axis at that instant. A device that opens at the same instant as the parting doesn't count
  as open yet. In every other case the body has no attitude to go by. A body flying on its own is a point
  mass. A whole airframe that has hung from a device since earlier has only the attitude it
  had when the device opened. So the simulator goes by the body's velocity through the air:
  - Take a device (any but a tumble) that was open just before that instant, deployed before it
    and not yet released. A body hanging from it points its forward end against that velocity
    (upward, as it falls), toward the device. The simulator assumes the device
    left through that end, as a main does once the nose cone is off. A payload let out under the
    airframe's parachute is pushed up, toward it. For a drogue that left between the booster and
    the avionics bay, the airframe more likely hangs near level, and this direction is a guess.
  - A body with nothing open, or only tumbling, points its nose along that velocity, as a stable
    rocket does.
  - A body moving through the air at under 1 mm/s, at its own apogee in still air say, points up.

  These are assumptions, not measurements ([ADR-086][adr-086])
  ([evidence row G20](../evidence.md#g20)). All the partings that fire on a
  body at one instant part it together. Each final body takes the pushes of the joints on its
  sides. So the order you list them in doesn't matter.
- A separation has no push. A payload always leaves forward. So a push on a payload in the nose's
  own section, which is closed at the nose, is refused when the flight starts. A pushed payload
  whose section's forward joint hasn't parted by the time it leaves is an error in flight.

In the example below, every piece's device opens as it leaves. There 1 N·s at each parting moves
the airframe's landing by 0.0 m (0.0 ft) and the payload's by 1.3 m (4.3 ft). The drag takes the
push away within seconds. A piece that coasts with nothing open keeps its push longer.

**A piece that tumbles.** A piece needs some drag of its own, or it falls as if in a vacuum. The
simulator can treat a nose cone with no parachute as tumbling; a real one may instead fall point
first, and faster. `Simulation::tumbling_piece(0)` gives the drag area of the nose cone tumbling on
its own, by the [tumble model](#tumble) over just its own parts. Use it as that body's device,
`Device::new("nose cone tumble", tumble, Trigger::Apogee).on_body(0)`, triggered with its ejection,
as the example below does.

- Piece $k$ is the piece nearest the nose in body $k$, numbered as in the table above.
- It is that piece's own area. A body that still carries another section, until that section's
  own parting, tumbles with its first piece's area only.

**A worked example.** The example
[`ejected_pieces.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/ejected_pieces.rs)
flies the 54 mm (2.1 in) test rocket on an I175 with a 250 g payload in its airframe. The wind is
4 m/s (13 ft/s) from the west. The nose cone leaves at apogee (16.12 s, 1,730 m (5,680 ft)) under a 0.45 m (1.5 ft) canopy. The airframe
comes down under a 0.9 m (3.0 ft) one. It lets the payload out at 300 m (984 ft) under a 0.6 m (2.0 ft) one. Each lands at
its own terminal speed, $v_e$ above, for its own mass and canopy in the air at the ground:

| Body | Mass (kg) | Flies on its own from (s) | Lands (s) | At (m/s) | speed $v_e$ (m/s) | East of the pad (m) |
|---|--:|--:|--:|--:|--:|--:|
| 0, the nose cone | 0.063 | 16.12 | 556.44 | 3.06 | 3.06 | 2,000.3 |
| 1, the airframe | 0.556 | 16.12 | 329.89 | 4.54 | 4.54 | 1,091.7 |
| 2, the payload | 0.250 | 264.41 | 329.50 | 4.57 | 4.57 | 1,090.1 |

The nose cone is light for its canopy, so it stays up 227 s longer and drifts 909 m (2,982 ft) further
downwind. The airframe's body weighs 0.806 kg until the payload leaves, then 0.556 kg. The
flight's own event list ends at the first parting. What happens to each body after that,
its canopy opening and the payload leaving the airframe, is in that body's own list
(`FlightResult::bodies`).

The example then flies the same rocket again with a 1 N·s push at each parting. The nose cone has
no canopy and tumbles:

| Body | Mass (kg) | Lands (s) | At (m/s) | speed $v_e$ (m/s) | East of the pad (m) | Moved from the first flight (m) |
|---|--:|--:|--:|--:|--:|--:|
| 0, the nose cone, tumbling | 0.063 | 129.40 | 14.8 | 14.8 | 253.9 | 1,746.4 |
| 1, the airframe | 0.556 | 329.78 | 4.54 | 4.54 | 1,091.7 | 0.0 |
| 2, the payload | 0.250 | 329.70 | 4.57 | 4.57 | 1,091.3 | 1.3 |

Tumbling, the nose cone comes down nearly five times as fast as under its canopy, and lands 1.7 km (1.1 mi)
nearer the pad. The push barely moves the other two. At 300 m (984 ft) it changes the payload's velocity by
4.00 m/s (13.1 ft/s), up toward the airframe's parachute. It changes the airframe's by 1.80 m/s (5.9 ft/s), down. That is $J/m$ for
each. The example prints the upward parts, +4.00 and −1.80 m/s (−5.9 ft/s). Within seconds the drag has
taken that away.

**Limits:**

- **A piece coasts with no drag until its device opens,** as every separated body does. Give it
  a parachute, or its tumble from the moment it leaves.
- **The push's direction is assumed** whenever the airframe isn't flying whole with nothing open
  ([evidence row G20](../evidence.md#g20)).
  It goes by the velocity through the air, as above. A payload always leaves forward.
  [`ejection_issue_warnings`](../api/hpr_sim/issues/fn.ejection_issue_warnings.html) names issue
  [#673](https://github.com/nrdptel/fusionspace-eridanus/issues/673) for such a push, and the
  example prints it. A push of zero, or one on the whole airframe with nothing open, doesn't warn.
- **No powered separation with ejections.** A sustainer flies on a design cut at its stage
  boundary, whose components aren't the pieces the ejections were given for. So it is refused,
  and so is an ejection ahead of a separation that would light a motor.
- **A piece's spin and attitude are not tracked**, as for a separated body.
- **A `.ork` file's recovery settings don't make ejections**, and HPR Sim has no names for pieces:
  you find the component ids in the design file.

The decision records on ejected pieces, [ADR-085][adr-085], and on the push and tumbling pieces,
[ADR-086][adr-086], have the reasoning.

## OpenRocket files and tests

How a `.ork` file's recovery is read and flown, and the tests and comparisons that check it.

### From an OpenRocket file

**A `.ork` file's parachutes and streamers fly as OpenRocket flies them. They land at OpenRocket's
speed to within 0.03% on 50 of its 53 example flights, and within 0.2% on all 53.** The function
[`hpr::ork::recovery`](../api/hpr/ork/fn.recovery.html) turns each parachute and streamer of the
configuration flown into one of the devices above. [`hpr sim`](../cli.md#hpr-sim) flies a
`.ork` file's devices through it. The model is OpenRocket's, not Knacke's, as the file's author
chose it. This is a check against another program only: no descent from a `.ork` has been
compared with a real flight. The decision record on flying a `.ork`'s recovery,
[ADR-153][adr-153], has the reasoning and the targets.

How each device flies:

- **Drag.** A parachute's drag area is $C_D \cdot \pi D^2/4$, with $D$ the canopy diameter and $C_D$ the
  file's value, or 0.8 when the file says `auto`. That default comes from OpenRocket's technical
  documentation (v13.05, section 4.2.5), which cites Hoerner's *Fluid-Dynamic Drag* (1965). A
  streamer's is the stated $C_D$ on its length times its width, or for `auto` OpenRocket's own
  estimate ([which streamer model is right](#which-model-is-right)).
- **Opening.** Each device opens fully at once, the file's delay after its event, with no filling
  time.
- **Events.** `apogee` opens at apogee. `altitude` opens the first time, on the way down, that the
  center of mass is at or below the stated height above the ground. `ejection` opens at the first
  [ejection charge](../glossary.md#ejection-delay) to fire in the device's own stage. Of the motors
  there that light and have a delay, that is the one whose charge fires first: its delay runs from
  the burn's end.
  `launch` opens the delay after launch.
- **The descent.** Once a device opens, the rocket is a point mass under the open devices' drag
  alone, the airframe's left out ([The descent](#the-descent)). That is OpenRocket's own model:
  "the entire drag coefficient of the rocket is assumed to come from the deployed recovery
  devices" (section 4.2.5).

**A worked example.** A parachute 0.6 m (2.0 ft) across, with $C_D$ set to `auto`, has a canopy of
$\pi \times 0.6^2/4 = 0.283\,\mathrm{m^2}$, and a drag area of $0.8 \times 0.283 = 0.226\,\mathrm{m^2}$. `hpr sim` prints it as
``recovery: `Main` at apogee, 0.226 m² of drag area``, then when it opened.

Some devices never open, and some are refused:

- **No device.** A device set to `never`, or to `ejection` on a plugged motor or one with no delay
  given, gives no device. `hpr sim` notes "`Main` never opens", with why.
- **No motor lights in its stage.** A device set to `ejection` opens at its own stage's charge
  (OpenRocket labels the setting "First ejection charge of this stage"). In a stage where no motor
  lights, it never opens, as in OpenRocket 24.12. The probe showed that a charge from another stage never
  opens it, whether the stages are joined or apart. Neither does a stage with no motor, a motor
  that never lights, or a plugged one. `hpr sim` notes "`Main` never opens: it opens at its
  stage's ejection charge, and no motor of its stage lights", and flies the other devices. Until
  [M4.5i](../decisions-and-roadmap.md#m4-5i), HPR Sim refused the configuration's whole recovery for
  it ([ADR-168][adr-168]).
- **Refused by name.** A device inside a part HPR Sim doesn't read, and one set to open by a word
  HPR Sim doesn't know. One set
  to open at `lowerstageseparation` opens at the split right behind its stage when that split
  comes with nothing left to burn ([Staging](staging.md#a-payload-dropped-with-nothing-left-to-burn)).
  It is refused otherwise. The flight then falls on its airframe alone, with the reason in its notes.
- <a id="a-height-above-the-apogee"></a>**A height above the apogee.** HPR Sim opens such a device at apogee, as RocketPy's numeric
  trigger does (`parachute.py:354-364`). OpenRocket's one probed run never opened it
  ([what the words mean](../format/ork.md#what-the-words-mean)).
  - Of the altimeter makers' manuals, two say what they do then
    ([the altimeters' main settings](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-deploy-logic.md#3-main-altitude-and-its-ground-reference)).
    Altus Metrum's: "If the apogee charge fires below this altitude, then the main charge will fire
    two seconds after the apogee charge fires"
    ([*The Altus Metrum System*](https://altusmetrum.org/AltOS/doc/altusmetrum.pdf), v1.9.22.2,
    p. 39). The Jolly Logic Chute Release lets go at once. The others don't say.
  - Against an Altus Metrum altimeter, the flight opens the main 2 s early. In those 2 s the rocket
    gains at most $g \times 2\ \mathrm{s} = 19.6\,\mathrm{m/s}$ (64 ft/s) of falling speed, and a
    drogue, if one is open, slows the speed it carries sideways through the air.
  - Near a vertical apogee, then, the flight's main opens slower than the real one, and its
    opening shock reads low. At an apogee with much sideways airspeed, the real main may open slower,
    and the flight's shock read high.
  - `hpr sim` notes when this happens, with the makers' rules. It checks a part dropped at a split
    against that part's own highest point. Python's `Flight` notes a parachute set by altitude
    the same way, in `flight.notes` and as a `UserWarning`; Python flies no splits
    ([Python](../python.md)).
- <a id="a-motors-charge-set-to-nothing"></a>**A motor's charge set to nothing.** A `.ork`
  motor's ejection charge fires in the flight only where a device, a split or another motor's
  ignition is set to it at its own instant. A device set to `ejection` opens at its stage's
  first charge; an `ejectioncharge` split or ignition comes the motor's delay after its burn ends.
  - A charge nothing fires with is left out. `hpr sim` and `hpr mc` note it
    ([issue #1274](https://github.com/nrdptel/fusionspace-eridanus/issues/1274)), naming the
    motor, its delay and when it fires: before or after apogee, or after its stage was dropped.
  - Before apogee, a real one can part the rocket while it climbs. A real charge fires unless the
    motor is plugged or the charge taken out.
  - A split set later than the charge, as a `burnout` split with a longer delay, doesn't count:
    the charge comes first.
- **The height's zero.** HPR Sim counts a height from the ground. OpenRocket counts it from where the
  center of mass starts on the pad. So HPR Sim opens a device set to a height that much lower.

**How close it is.** `cargo xtask ork-flights` flies each configuration of OpenRocket's examples
that HPR Sim flies a second time, with its devices. It compares the result with OpenRocket 24.12's own
flight ([the report's descents][ork-descents]). The targets were set before measuring. Each
deployment is to be within 0.1 s or 2% of OpenRocket's time, whichever is larger. The landing speed
and the flight time are to be within 5%. All 53 descents are compared. On the 7 configurations that
drop stages under power, it is the sustainer's descent. On the 6 that drop a payload with nothing
left to burn, it is the payload's. In each, it is the branch OpenRocket's record keeps
([Separation](#separation-in-a-ork-file)).

- 49 flights: all 53 less the *Base drag hack*'s three and one of *Pods-\-powered with recovery
  deployment* (both below). The landing speed is +0.00% to +0.02% off
  OpenRocket's, and the flight time −5.14% to +2.90% (2.12% on average, either way). Most are
  shorter than OpenRocket's, since HPR Sim's rocket climbs less high. Among them
  are two of *Pods-\-powered with recovery deployment*. On its booster's flight, the two pods'
  parachutes open at launch + 5.35 s in both programs, and the flight time is −2.32% off.
- One of the 49 misses the flight time's target: *Three stage low power rocket* on C6-7, C6-0,
  C6-0, at −5.14%. Its apogee is 5.39% below OpenRocket's
  ([Staging](staging.md#against-openrocket)), so it has less far to fall. It lands within 0.009% of
  OpenRocket's speed, and its parachute opens on time.
- 38 of the 49 meet every target as written. The other 10 miss only on a deployment's time.
  All 10 reach an apogee 1.49% to 4.87% below OpenRocket's, a climb gap the same report shows. And
  OpenRocket opens a device set to a height at the end of its time step. That is 0.06 to 12.6 m (0.20 to 41.3 ft) below
  that height over the 15 such deployments. It is 0.36 to 11.2 m (1.2 to 36.7 ft) on the 10 that miss.
- With those two taken out, 9 of the 10 are within every target. The largest gap from
  OpenRocket's time left on them is 0.36 s. The tenth, *Dual parachute deployment* on a G64W-P, has 0.256 s left on its main, against
  a target of 0.250 s. That is what "met once sized" means in the report: each deployment that misses is
  held instead by what is left of it. For a device opened at apogee this holds by construction,
  as it takes out the apogee's own time. The evidence on the descent itself is the landing speed.
  On the dual-deploy flights it is also the drogue's speed as the main opens, within 0.07% of OpenRocket's on 5 of 6.
- 33 devices are timed by a motor's charge. HPR Sim fires each up to 0.17 s sooner, since it starts the delay at
  the burn's end and OpenRocket at the thrust curve's last point
  ([where the delay starts](motor.md#delays)). With that taken out, the two agree to 0.001 s.
- The *Base drag hack*'s three flights
  ([a part set to no drag](../format/ork.md#a-part-set-to-no-drag)) land 0.11% to 0.12%
  faster than OpenRocket, and their flight times are −2.73% to +2.26% off. All three meet every
  target.
- The last flight is `[C6-7; B6-0]` of *Pods-\-powered with recovery deployment*. Its unstable
  sustainer turns over before apogee in OpenRocket and climbs in HPR Sim, 53.83% higher
  ([why](../format/ork.md#flights-openrocket-aborted)). It lands at OpenRocket's speed (+0.00%), but
  its flight time is +64.96% off.
- The private designs. On 34 descents, published only as differences
  ([report][library-report]), the landing speed is −1.58% to +0.04% off OpenRocket's and the
  flight time −7.80% to +3.13%. 19 of 34 meet every target as written, and 29 do once each
  deployment that misses is held by what is left of it. That sizing rests on numbers the private
  report does not publish. The other 5 are the five flights of one design, `C03`. Their apogees are 6.09%
  to 7.43% below OpenRocket's, and their flight times 5.70% to 7.80% shorter. The −1.58% landing
  speed is not explained.

<a id="separation-in-a-ork-file"></a>**A stage that drops away under power.** Each device rides
the part its stage is in ([`hpr::ork::separated_recovery`](../api/hpr/ork/fn.separated_recovery.html)),
and each event is that part's own: `apogee` is the part's own apogee. After the split each part
is a point with no airframe drag ([Separation](#separation)), so a part needs a device from the
split. The booster [tumbles](#tumble) from the split until its first own device in file order
opens, which releases the tumble ([`hpr::ork::tumbling`](../api/hpr/ork/fn.tumbling.html)). A
sustainer with no device of its own tumbles from its apogee. `hpr sim` flies it this way
([Separation](../cli.md#separation)). On the *Two stage high power rocket*'s two configurations,
the sustainer's landing speed is +0.00% off OpenRocket's and its flight time −1.02% and −1.30%.
On both, the main opens before OpenRocket's, past its target: 1.95 s on the H148R-0 and H148R-0
configuration, and 2.56 s on the I357T-14, then I59WN-P one. Their apogees are 3.87% and 2.92% lower,
and OpenRocket opens the main 8.9 m (29 ft) and 8.7 m (29 ft) below its set height.
With both taken out, as *How close it is* above does, 0.11 s and 0.17 s are left, within the target
([ADR-159][adr-159], powered separation in `hpr sim`).

**What it leaves out.** The booster's own descent is not validated
([evidence row G13](../evidence.md#g13)): OpenRocket flies it as a rigid
body, and its record keeps only the sustainer's branch. A tumbling booster falls side-on from the
split, where a real one flies nose-first for a while. So its peak and landing are likely too low
and too close to the pad ([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)). `hpr sim`
flies a configuration whose separation can only come after apogee as one stack, with a note.
With every device open on one body, its descent rate is $\sqrt{2 \sum m g / (\rho \sum C_D S)}$. That lies
between the parts' own rates. So where each part has a parachute, the one heaviest for its parachute lands faster
than the speed printed, and the one lightest for its parachute drifts farther. On a 0.5 kg payload and a 2.5 kg booster, each
under a 0.6 m (24 in) parachute with a drag coefficient of 0.8, in sea-level air, the printed 10.3 m/s (34 ft/s) is 13.3 m/s (44 ft/s) for the booster.
Several separations under power fly, one after another
([M4.5g2](../decisions-and-roadmap.md#m4-5g2), several separations). A payload dropped with
nothing left to burn flies when its own device opens at the split
([M4.5g3](../decisions-and-roadmap.md#m4-5g3), a payload's split).

### Verification

`crates/hpr-sim/src/recovery.rs`'s tests, all analytic (checked against exact answers) unless they
name the [oracle](../glossary.md#oracle):

| What | Result |
|---|---|
| Knacke's $v_e$ against a case from Loft, this project's predecessor (1.1 kg, 1 m (3.3 ft) flat canopy, $C_D$ 0.8, $\rho$ 1.225) | 5.294 m/s (17.37 ft/s), as Loft printed |
| A descent from rest against the closed-form fall under quadratic drag (2 km (1.2 mi), uniform air, constant gravity) | within 3e-8 of the terminal speed $v_t$ over the whole descent; the landing time within 1e-5 s of the closed form's 204 s |
| Drift in a steady wind, entered drifting with the air, no Earth rotation | exactly the wind times the time of flight (1e-8); the fall itself within 1e-4 of the closed form |
| The steady descent with the load's drag kept, by hand (8 kg, a 0.109 m² drogue, 0.235 m² more for the airframe, $\rho$ 1.10) | 36.175 m/s (118.68 ft/s) falls to 20.363 m/s (66.81 ft/s), a ratio of 1.7765 |
| Valetudo under three drogues with the airframe's drag beside them ([the table above](#airframe-drag)) | every figure of the table; the flown ratio above 1 and no more than the steady one; the landing farther downwind each time |
| A descent's stretches, with the main's opening releasing the drogue or not | each stretch's open drag area and its ends; none for a flight that didn't end on the ground as one vehicle |
| The airframe's stand-in beside a drogue that opens on a timer, on the way up | it waits for apogee and leaves the apogee where it was; opened with the drogue it cuts the apogee by more than 30 m (98 ft) and ends the fall more than 2 s sooner |
| The Coriolis drift of a 3 km (1.9 mi) descent, Earth rotation on | 0.3666 m (1.203 ft) east against the steady prediction $2\Omega \cos\varphi \cdot v_t^2/g \cdot T$ = 0.3685 m, 0.52% apart, and 29 µm north |
| Knacke's time law, $t_f = n D_0/v$ and $(t/t_f)^j$, on a climbing rocket, where the time leads throughout | the recorded drag area to 1e-9 of $(C_D S)_0$ |
| Inflation against instant opening (deployed at 60 m/s (197 ft/s) under a 1.5 m (4.9 ft) flat circular canopy) | peak load 1,615 N against 3,020 N instant (a ratio of 0.53), between the closed-form 1,527 N without gravity and 1,670 N with it |
| A canopy on Knacke's fill constant opened at apogee, off a vertical rail in still air ([#1811](https://github.com/nrdptel/fusionspace-eridanus/issues/1811)) | full 12 m (39 ft) lower, its $n D_0$, to 1 mm (0.04 in). Knacke's time from the airspeed there would be over 100 times as long |
| The same from rest to 60 m/s (197 ft/s), down, up and across, in still air and in wind | time to full, height lost and top speed follow a separate integration to 2e-5 s, 0.3 mm (0.01 in) and 3 mm/s (0.01 ft/s) |
| The same on a separated body, its drogue released as the main fills | the body falls 12 m (39 ft) to 2 mm (0.08 in) before the drogue goes |
| A motor-delay device on AeroTech's L400W, whose curve runs 3.65 s past its burn's end ([#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813)) | fires its delay after the thrust falls past the threshold, 5% of its peak |
| One $C_{D0}$ against the real one's ends, on long lines and on short ones, in a 5 m/s (16 ft/s) wind ([#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741)) | time and drift read 3% to 11% short on long lines, landing energy 3.5% to 14% low on short ones, both as [above](#which-way-one-drag-coefficient-errs) |
| An oversized canopy (5 m (16 ft)) opening at 100 m/s (328 ft/s), 10 km (6.2 mi) of descent at 2.95 m/s (9.7 ft/s) | lands in 3,392 s in 6,914 accepted steps and 2 rejected (a mean step of 0.49 s, where Loft's explicit [RK4](../glossary.md#dormand-prince-and-rk4) needed a 2e-4 s floor) |
| A deployment with a 0.7 rad/s body rate, and another inside the burn in a crosswind | the center of mass keeps its velocity across the handover to 1e-12, and the nose tip's moves by exactly $\boldsymbol{\omega} \times \mathbf{r}_{\mathrm{cg}}$, turned into the launch frame |
| A whole flight: drogue at apogee with a lag, main at 300 m (984 ft), drogue released | events in order; each stage settles within 2% of its own $v_e$ |
| Two devices triggered at the same instant | both open in the same pass, and the descent settles at the $v_e$ of the **sum** of their drag areas |
| A device released before its own charge fires | it is recorded as triggered and never deploys; the descent stays at the open device's $v_e$ |
| A drogue released by a main that fills over 2 s | the release waits for the end of filling, the drag area never falls below the drogue's, and the descent never speeds up |
| An apogee charge on a flight that starts descending | it fires at the first step (there is no apogee event to find), and a climbing start still waits for the apogee |
| Two user events and an altitude device on one flight | the user events keep their numbers and fire during the descent, in height order |
| The same recovered flight flown twice | bit-identical rows, events, final sample and step counts ([Loft lesson L24](../decisions-and-roadmap.md#l24): a run does not mutate the simulation) |
| A separation at apogee of the two-stage test design, canopy on the sustainer and tumble on the booster | both bodies land: the 0.550 kg sustainer at 729.0 s and 2.11 m/s (6.9 ft/s) under its 1.8 m (5.9 ft) canopy, the 1.13 kg booster at 107.5 s and 16.7 m/s (54.8 ft/s) tumbling; the masses add to the 1.68 kg stack to 1e-12 and each lands within 0.1% of its own $v_e$ |
| The linear momenta of the bodies at a separation with a 0.6 rad/s body rate | add to the stack's to 1e-9, and each body starts at its own center of mass to 1e-12 (0.817 m (2.68 ft) apart on this design) |
| A separation while the booster's motor burns | refused in flight, with the booster's burnout time in the error |
| A separation while still climbing at 100 m/s (328 ft/s) | both bodies find their own apogee, above the 1,400 m (4,593 ft) the test asks for, fire there, and land within 1% of their own $v_e$ |
| A timed separation, and a height separation | fire at their own time to 1e-9 s and at their own height to 1e-6 m, rather than at the next boundary that happens to exist (found in review: one fired 186 s late, another never) |
| A body that runs out of time | says `TimeCap` in its own `BodyFlight`; `FlightResult::bodies_landed` is false and `landings()` is short |
| A body whose device never fires (a timer set after it lands) | refused in flight, naming the body, rather than landed at the speed of a fall with no drag |
| A body whose canopy opened on the stack just before the separation (an apogee separation with an apogee parachute) | lands: the open canopy counts, though its deployment is in the flight's events, not the body's (found with [M1.9a](../decisions-and-roadmap.md#m1-9a)) |
| A timed separation known to precede the booster's burnout | refused when the separation is given; a height one that a climbing rocket passes early is refused in flight |

The ejected pieces' tests are in `crates/hpr-sim/src/pieces.rs`, also analytic:

| What | Result |
|---|---|
| The nose cone at apogee and a 250 g payload at 300 m (984 ft), from the pad in a 4 m/s (13 ft/s) wind, in uniform sea-level air (not the example's atmosphere, so its numbers differ) | all three land, each under its own canopy; the payload leaves at 300 m (984 ft) to 1e-6 m; landings pinned (the nose cone 896.7 m (2,942 ft) further downwind than the airframe, 4 m/s (13 ft/s) times its 223.7 s longer descent to 1%) |
| The masses at each parting, with wind and a 0.6 rad/s body rate | the two bodies at the first parting, and the three pieces, add to the rocket's mass to 1e-12; the nose cone and the payload are their own components' masses to 1e-12 |
| The linear momenta at each parting | at the first, from the rigid stack, they add to the stack's to 1e-9, and the nose cone starts at its own center of mass to 1e-12; at the second, on the way down, they add up by construction (one shared velocity), so only the masses test anything there |
| Each piece's landing in uniform air | within 0.1% of its own $v_e$, the airframe's at its mass after the payload left |
| An ejection with a separation (the two-stage test design, both at apogee) | the booster is body 1 and the airframe body 2; the booster's mass is its stage's and motor's, and the three add to the stack's, to 1e-12 |
| A payload whose trigger comes after the landing | never leaves: its airframe lands with both pieces, and the two bodies add to the rocket's mass |
| Two partings firing in one pass on the way down (the two-stage design, three joints), given in either order | each piece counted once: the four bodies add to the stack's mass to 1e-12, and the nose cone and the interstage are their own components (found in review: the interstage was counted twice, 1.77 kg landed from 1.68 kg) |
| An airframe whose own mass is overridden, but not what it holds | still divides: the payload is its own mass, and the pieces add to the rocket's, to 1e-12 |
| A powered separation with ejections, an ejection ahead of a separation that lights a motor, an ejection timed from a motor with no ignition | each refused with its own reason |
| Partings the design can't make: an unknown id, a joint aft of an internal part or of the tail, a body component or an external part as a payload, a payload inside another, two at one joint, one payload twice, an overridden stage or covering override | each refused with its own reason, naming the component |
| An ejection during the burn, a height below the ground, a body without a device, a device on a body nothing makes | refused, the last when the flight starts |
| A 1 N·s push at both partings, from a stack tilted 60° up toward 30° east of north, in wind, moving sideways and turning at 0.6 rad/s | each body's velocity changes by $J/m$ to 1e-9 against the same flight unpushed. At the first parting that is along the hand-computed rail axis, 15.9 m/s (52 ft/s) on the nose cone. At the second, the airframe under its canopy, it is 4 m/s (13 ft/s) on the 250 g payload, against its velocity through the air. The momenta add up to 1e-9 at both, and every piece still lands within 0.1% of its $v_e$ |
| The same push at 300 m (984 ft) with the airframe's canopy not yet open | the payload is pushed down its velocity through the air, 4 m/s (13 ft/s), and the airframe the other way, to 1e-9 |
| A nose cone pushed off at 300 m (984 ft) from a stack that has hung from a drogue since apogee | pushed against its velocity through the air to 1e-9, not along the attitude frozen at apogee (found in review: it went along the frozen axis) |
| A push at a body's own apogee, climbing straight up in still air with nothing open | straight up, 4 m/s (13 ft/s) on the payload, to 1e-9, where along its flight would point down |
| A separation and a pushed nose cone at apogee (the two-stage design) | the booster, the separation's body, gets no push; the nose cone and the sustainer's airframe get $\pm J/m$ along the axis to 1e-9; the momenta add up to 1e-9 |
| Two pushed partings at one instant on the way down (the two-stage design), given in either order | by hand, the nose cone $+J/m$, the airframe between the joints 0, the interstage $-J/m$, each to 1e-9; the momenta add up to 1e-9, and the landings agree between the orders to 1e-6 m (found in review: taken one at a time, the order moved the nose cone's push from 15.85 to 17.66 m/s (52.0 to 57.9 ft/s)) |
| The airframe's canopy opening at the same instant as the payload leaves | not yet hung from: the payload is pushed down its flight, 4 m/s (13 ft/s), whether the canopy opens at once or fills over a second (found in review: the push flipped with the inflation law) |
| A pushed payload let out at apogee while its section's forward joint waits for 300 m (984 ft) | an error in flight, at the ejection's time |
| A stack with only a tumble since apogee, the nose cone pushed off at 300 m (984 ft) | along its velocity through the air, to 1e-9: a tumble is nothing to hang from |
| A drogue since apogee released by a main that opens at 300 m (984 ft) as the nose cone leaves | still hung from: against the velocity through the air, to 1e-9, whether the main opens at once or fills over a second (found in review: the push flipped with the law) |
| One charge pushing off the nose cone and letting the payload out, both at apogee | by hand, along the axis: nose cone `+1 N·s`, payload `+1 N·s`, airframe between them `−2 N·s`, each over its own mass to 1e-9 |
| A pushed payload in the booster, behind a separation, with the builders in either order | accepted both ways, and every piece lands; without the separation it is in the nose's piece and refused at the start, and so is one in the sustainer's airframe with it |
| A drogue since apogee cut away at 600 m (1,969 ft) by a tumble, the nose cone pushed off at 300 m (984 ft) | hung from nothing by then: along the velocity through the air, to 1e-9 |
| A parting on the way down with no push | the body after it has the same point and velocity, and its mass without the piece; only partings record a body after |
| A nose cone tumbling on its own after apogee, in uniform sea-level air | its drag area is 0.56 times its tangent ogive's closed-form side area, to 1e-12; it lands at 13.85 m/s (45.44 ft/s), its model's $v_e$ to 1e-6 (the example's 14.8 m/s (48.6 ft/s) is in its own, thinner air at 1,400 m (4,593 ft)) |
| The tumbling drag areas of an airframe cut into a nose cone and the rest | add to the whole airframe's to 1e-12; a payload or a piece not made is refused |
| A push that is negative, NaN or infinite | refused when the ejections are given; one on a payload in the nose's own section when the flight starts |

#### Against RocketPy

HPR Sim's descent is compared with RocketPy's for five of RocketPy's example rockets, a
[code-to-code comparison](../glossary.md#code-to-code-comparison). **Every compared number agrees
within 3%, and most within 0.1%** (22 of the 30 in the [validation report][report]). The largest
gaps, in order:

- NDRT 2020's north drift: +2.86%. HPR Sim carries it 50.8 m (167 ft) south, 2.86% further than RocketPy
  does. NDRT's main has a drag area of 16 m². RocketPy's
  [added mass](../glossary.md#added-mass), which HPR Sim leaves out, is the likely cause. No test has
  isolated it yet.
- Valetudo's north drift: −1.77%. That drift is 19 µm, from the Earth's rotation alone, so a
  tiny difference is a large fraction ([its own section](#valetudos-north-drift) below).
- Valetudo's whole drift: −0.889% from RocketPy's, of 0.19 m (0.62 ft), also from the Earth's rotation alone.
- NDRT 2020's descent time: +0.71% longer in HPR Sim, likely the same added mass.

**How the comparison is run:**

- [`validation/oracles/rocketpy/recovery.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/rocketpy/recovery.py)
  flies RocketPy's own parachute phase for the five rockets and writes what it computes to
  [`validation/fixtures/recovery/rocketpy-descent.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/recovery/rocketpy-descent.json).
  The test `descent_matches_rocketpy_examples` replays each case in HPR Sim.
- Both codes start from the same declared state after burnout, near apogee. The first device opens
  at once. Its lag is overridden to zero, so no ballistic stretch, flown under each code's own
  rocket aerodynamics, comes between them.
- Both get the same $C_D S$, the same deployment settings and the same wind. RocketPy's random
  noise on each parachute is set to zero, and HPR Sim flies RocketPy's formula for gravity (see
  *Gravity* below).
- The test checks that the two environments agree first, then compares the descents.
- The oracle runs at `rtol = atol = 1e-8`: its relative and absolute
  [tolerances](../glossary.md#tolerance), how much error each step may make, both 1e-8
  ([scientific notation](../glossary.md#scientific-notation) for 0.00000001). Run again at 1e-6,
  it moves every compared metric by at most 4e-6 relative (the fixture's
  `solver.relative_change_from_loose`), far below the gaps. The one larger entry, 2.1e-3, is
  Valetudo's north drift of 19 µm, which has [its own section](#valetudos-north-drift) below.

**The results.** Measured as HPR Sim's difference from RocketPy, with HPR Sim's own figure in brackets (September 17, 2026):

| case, with its settings | descent time | descent rate under the drogue | impact descent rate | drift | worst drift component |
|---|--:|--:|--:|---|---|
| Calisto (drogue 1.0 m², main 10 m² at 800 m (2,625 ft), wind 5 E / 2 N) | +0.08% (257.27 s) | −0.01% (18.0 m/s (59.1 ft/s)) | −0.03% (5.45 m/s (17.88 ft/s)) | +0.08% (1,386.0 m (4,547 ft)) | +0.08% |
| Valetudo (drogue 0.4537 m², no wind) | −0.02% (45.76 s) | n/a | +0.00% (17.6 m/s (57.7 ft/s)) | −0.89% (0.19 m (0.62 ft), Coriolis only) | −1.77% (north, 19 µm; +2704% under HPR Sim's own gravity, [issue #27](https://github.com/nrdptel/fusionspace-eridanus/issues/27)) |
| NDRT 2020 (drogue 0.438 m², main 16.05 m² at 167.6 m (550 ft), sheared wind) | +0.71% (61.60 s) | +0.01% (28.2 m/s (92.5 ft/s)) | +0.01% (4.60 m/s (15.09 ft/s)) | +0.28% (327.9 m (1,076 ft)) | +2.86% (north, −50.8 m (−167 ft)) |
| Prometheus 2022 (drogue 0.467 m², main 5.78 m² at 457.2 m (1,500 ft)) | +0.08% (153.50 s) | −0.01% (26.4 m/s (86.6 ft/s)) | −0.03% (7.32 m/s (24.02 ft/s)) | +0.08% (1,237.1 m (4,059 ft)) | +0.09% |
| Juno III (drogue 0.885 m²) | −0.02% (53.56 s) | n/a | −0.01% (22.4 m/s (73.5 ft/s)) | −0.02% (457.9 m (1,502 ft)) | −0.02% |

- Every metric is inside the 3% that the parachute milestone
  ([M1.7a](../decisions-and-roadmap.md#m1-7a)) set. The descent rate under the drogue, where a
  case has a main, agrees to 0.01%.
- The later devices' trigger heights agree to −0.01%, −0.17% and −0.01%. RocketPy's trigger
  sampling (below) accounts for them.
- Both simulators land within 1% of Knacke's $v_e$ for the device that is open, computed from
  HPR Sim's own air and gravity at the site.
- These numbers use RocketPy's gravity and wind interpolation, not HPR Sim's defaults.
  - Gravity: the comparison has flown RocketPy's gravity model since
    [issue #27](https://github.com/nrdptel/fusionspace-eridanus/issues/27). Under HPR Sim's own
    gravity the drifting cases read a little closer (Calisto +0.06% rather than +0.08%). That was
    measured once when the comparison switched, and no test pins it. The drifting cases read closer because the
    vertical's turn downrange pushes the rocket back toward the pad and cancels part of a real
    difference. The
    like-for-like number is the honest one.
  - Wind: here both codes interpolate the wind by its east and north components, as RocketPy does.
    For a table of wind levels, HPR Sim's default is to interpolate speed and direction instead
    ([Wind](wind.md)). Only NDRT 2020's wind changes with height; the other four cases have one
    wind at every height, where the two ways agree. What HPR Sim's default would do to NDRT's drift
    has not been measured.

**What still differs between the two codes:**

- **Added mass.** HPR Sim has none. RocketPy's carries no weight, so it changes no steady descent
  rate, only the response just after an opening. It is most likely the largest difference.
  - RocketPy's added mass for NDRT's main is 15.9 kg, against the rocket's 20.8 kg, so its response
    to the opening is slower.
  - That most likely lengthens the descent (+0.71%) and, in a wind that shears with height, moves
    the smaller drift component by 2.86%.
  - A cited apparent-mass model would show whether it closes that gap.
- **When a trigger fires.** RocketPy checks its triggers on a grid of `1/sampling_rate` (100 or
  105 Hz), anchored at $t = 0$. It checks only over the span after its first accepted step. HPR Sim has no
  sampling rate: its [event](../glossary.md#event) finder locates the crossing.
  - So RocketPy's first deployment is 2.5 ms late in the four 105 Hz cases, and 13 ms late in
    Prometheus's.
  - Its test, height below the setting ($h < \text{setting}$), can fire only at or **below** the setting.
    The overshoot is at most one sample of fall, the descent speed over the sampling rate
    ($v_z/\text{rate}$). That is 0.17 m (0.56 ft)
    for Calisto and 0.27 m (0.89 ft) for NDRT (about 0.01 s of descent).
  - The fixture records the heights at those triggers: 800.07 m (2,624.9 ft), 167.93 m (551.0 ft),
    457.26 m (1,500.2 ft). They come from
    the spline RocketPy fits through its stored samples for *reporting*, not from the continuous
    solution between steps that its trigger read. So they sit just above the setting instead.
  - The table compares HPR Sim's trigger heights with those reported values, the closest the fixture
    can come. The difference is the same size either way.
- **Release against replacement.** HPR Sim sums its open devices, and releases the drogue when the
  main is full; RocketPy holds one $C_D S$ and replaces it. For these cases, whose canopies open
  instantly, the two are the same.
- **Wind: no difference.** Both codes interpolate the declared wind by its east and north
  components. The test holds HPR Sim's to RocketPy's samples within 1e-9 m/s in each, NDRT's
  sheared profile included.
- **Atmosphere.** HPR Sim evaluates the 1976
  [standard atmosphere](../glossary.md#standard-atmosphere); RocketPy interpolates a 100-point
  pressure table over 0 to 80 km (0.0 to 50 mi). Over the fixture's 23 samples they differ by at most 4e-4 in
  density, which the test gates at 5e-4.
- **Gravity: the same size, a different direction.** RocketPy's "Somigliana" formula is
  [WGS 84](../glossary.md#wgs-84) [normal gravity](../glossary.md#normal-gravity), and HPR Sim's
  agrees with the fixture's samples to 1e-8 (the worst of 23 is within 5e-9 relative). The two point it
  differently, and for a long time this page compared only the size.
  - RocketPy applies gravity to the vertical axis alone (`Flight.u_dot_parachute`, `flight.py:2777`,
    where only `az` carries a gravity term).
  - HPR Sim's default, `GravityModel::Ellipsoidal`, uses the full normal-gravity **vector**. Above
    the ellipsoid it tilts slightly toward the equator ([Gravity](gravity.md)), in proportion to
    height above the ellipsoid. That is 4.0e-6 m/s² sideways at Valetudo's site at ground level, and 8.7e-6
    m/s² at 1,468 m (4,816 ft), where Valetudo's descent starts.
  - Over the fixture's 23 gravity samples the tilt runs from +6.9e-6 m/s² (north) at Valetudo's
    top sample, 1,168 m (3,832 ft). It reaches −3.3e-5 m/s² (south) at Calisto's 4,400 m (14,436 ft).
  - HPR Sim's vector also turns with the local vertical downrange, by $g \cdot d/R$. Here $d$ is the distance
    drifted and $R$ the Earth's radius. That is 2.1e-3 m/s² at Calisto's 1.4 km (0.87 mi) of drift, about 60 times
    the largest tilt. Over Valetudo's 0.19 m (0.62 ft) it is about 3e-7 m/s², so there the tilt is
    the larger.
  - The parachute milestone's test ([M1.7a](../decisions-and-roadmap.md#m1-7a)) used to compare
    gravity by its size alone, so it could see neither. This comparison and the validation suite
    now both fly `GravityModel::VerticalTaylor`. HPR Sim ships it as RocketPy's own formula for
    like-for-like comparisons. Both check the gravity **vector**, not its length.
- **Geometry.** HPR Sim flies over the curved ellipsoid and measures heights along its perpendicular
  ([ellipsoidal height](../glossary.md#ellipsoidal-height)); RocketPy's height $z$ is measured in a
  flat frame. Over Calisto's 1.4 km (0.87 mi) of drift the curvature is 0.15 m (0.49 ft) of height, 0.03 s of descent time.

##### Valetudo's north drift

This tiny number is worth its own section, because it is the one that found the gravity difference
above.

- What to expect. In still air, Valetudo's north drift comes from the
  [Coriolis acceleration](../glossary.md#coriolis-acceleration) alone. The falling rocket picks up a
  small eastward velocity $v_{\mathrm{east}}$ from it. The same acceleration acting on that eastward
  motion pushes it slightly north (Valetudo's site is in the southern hemisphere). The horizontal
  velocity relaxes to a drag balance in about $v_t/g \approx 1.8\,\mathrm{s}$, with $v_t$ the terminal speed. So
  $v_{\mathrm{north}} \approx -2\omega_z v_{\mathrm{east}} \cdot v_t/g$, with $\omega_z$ the vertical part of the Earth's rotation. That
  integrates to 2.0e-5 m over the descent. RocketPy gives 1.9653e-5 m.
- What HPR Sim gave at first. The parachute milestone
  ([M1.7a](../decisions-and-roadmap.md#m1-7a)) didn't compare this component; the validation harness
  ([M2.1a](../decisions-and-roadmap.md#m2-1a)) does. When it first did, HPR Sim read 28 times
  RocketPy's: 5.51e-4 m (0.55 mm (0.022 in)), under HPR Sim's default gravity. The tilt of that gravity,
  integrated down the 800 m (2,625 ft) of descent, $(1/g) \int_0^{800} g_{\mathrm{north}}\, \mathrm{d}z$ = 5.2e-4 m. That accounts for the
  difference to within a few percent
  ([issue #27](https://github.com/nrdptel/fusionspace-eridanus/issues/27)).
- What it gives now. Flown against RocketPy's own gravity formula, as the validation suite
  does, HPR Sim gives 1.93e-5 m, −1.8% ([validation report][report]). Both codes carry the same
  Coriolis term (HPR Sim in `dynamics.rs`; RocketPy in `flight.py:2779-2783`). On this evidence
  neither is wrong: they were being asked different questions.

[adr-012]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0012-recovery-drag-areas-triggers-inflation-and-the.md
[adr-013]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0013-streamer-and-tumble-drag.md
[adr-014]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0014-separation-bodies-their-masses-and-their.md
[adr-085]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0085-ejected-pieces-an-airframe-that-parts-at-any.md
[adr-086]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0086-ejection-impulse-and-tumbling-pieces.md
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md
[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
[m2-12]: ../decisions-and-roadmap.md#m2-12
[adr-153]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0153-a-orks-recovery-flown-as-openrocket-flies-it.md
[adr-159]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0159-a-powered-separation-in-hpr-sim.md
[adr-168]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0168-pods-powered-flies.md
[ork-descents]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#descents
[library-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-library-flights.md
