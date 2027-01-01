# Staging

Learn how HPR Sim lights each motor at its own time, drops a booster under power, and flies each
part to its own landing.

## In short

- **What it models:** motors that light at their own times, and a rocket that drops its booster
  under power, or several stages in turn. A motor can light at launch, at a time, a delay after
  another motor burns out, a delay after its stage is freed, or never. The stack can come apart
  ([separation](../glossary.md#separation)) with the forward part still to burn. That part (the
  [sustainer](../glossary.md#sustainer)) flies on with its own shape and mass. The aft part
  (the [booster](../glossary.md#booster)) falls back to its own landing.
- **Sources:** no new physics. The flight is the same rigid-body flight
  ([Rigid-body flight](flight.md)). The masses are the same sums ([The design
  tree](design.md#motors-and-configurations)). The booster's descent is the same descent
  under a recovery device ([Recovery](recovery.md#separation)). What is new is when each motor
  burns, and which rocket is flying.
- **How well it is validated:** against OpenRocket, not against a real flight. OpenRocket's
  two-stage, three-stage, cluster and air-start examples are read from their `.ork` files. On
  OpenRocket's own curves, 14 of their 15 flights are within 5% of OpenRocket's apogee, and all 15
  within 5% of its largest speed. The one outside is *Three stage low power rocket* on C6-7, C6-0,
  C6-0. Its apogee reads 5.39% low, the flattering side for a waiver's ceiling. Every one of the 15
  now reads low. HPR Sim's base drag is set on measured bases, and is higher than OpenRocket's at
  low speed. One more
  staged example misses. The second configuration of *Pods-\-powered with recovery deployment* reads
  37.93% low in apogee, as its sustainer turns over before apogee in both programs
  ([the flights](../format/ork.md#the-simulators-flights-against-openrockets)). Five
  apogees are compared with OpenRocket's flight with no parachute, since its parachute opened
  before apogee ([Against OpenRocket](#against-openrocket)). A payload dropped with nothing left to
  burn flies under its own parachute from the split. On OpenRocket's two payload examples, its
  apogee is 0.47% to 3.13% below OpenRocket's ([A dropped
  payload](#a-payload-dropped-with-nothing-left-to-burn)). Boosters strapped beside the core burn
  with it and drop at their own separation. On OpenRocket's *Parallel booster staging*, HPR Sim's
  apogee is as much as 3.12% below OpenRocket's ([Boosters beside the core](#boosters-beside-the-core)).
  Tests pin the bookkeeping. Ignition times hold to 1e-12 s, and the mass step at the split to
  1e-12 of the mass. While the sustainer is not yet burning, the two parts' momenta hold to 1e-9 of
  the stack's.
  The flight of a dropped booster or middle stage after its split is not validated at all
  ([evidence row G13](../evidence.md#g13)).
- **What it leaves out:**
  - **The booster's own airframe drag.** After the split the booster is a point: a mass with only
    its recovery device's drag. So the simulator requires a device on it that opens at the
    separation, usually [tumbling](../glossary.md#tumble-recovery), and refuses the flight
    otherwise. It tumbles the booster side-on from the instant it separates. A real finned
    booster flies nose-first for a while first. So the modeled booster slows far faster than a real
    one would. Treat the booster's peak and landing point as rough. They are likely too low and too
    close to the pad ([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179), a model of the booster's
    own drag).
  - Any push from the separation (no charge or spring), the air flowing between the parts as they
    part, and the booster's orientation as it falls.
  - A drag or normal-force table from another program (`Simulation::with_drag_table`), or a drag
    model of your own ([Models of your own](../custom-models.md)). Either describes the whole
    stack, so a powered separation under one is refused.
  - With more than one separation, one that leaves nothing ahead of it to burn, such as a payload
    released after the stages ([Several separations](#several-separations)).
  - **The thrust a booster dropped still burning had left.** A `.ork` stage's first burnout can
    drop the stage's other motors while they burn, as OpenRocket does. The dropped part flies with
    no thrust, so its flight leaves out the impulse they had left, which `hpr sim` states
    ([Dropped still burning](#a-booster-dropped-still-burning)).

## Using it today

A JSON design file sets when each motor lights. The separation is set in code, or read from a `.ork`
or `.hpr` file. `hpr sim` flies a
`.ork` file's powered separation, each parachute and streamer on its own part
([Separation](../cli.md#separation); [M4.5g1](../decisions-and-roadmap.md#m4-5g1), powered
separation in `hpr sim`). It flies several powered separations in turn
([Several separations](#several-separations)). It also flies a payload dropped with nothing left
to burn, when its own device opens at the split
([Dropped payload](#a-payload-dropped-with-nothing-left-to-burn)). It flies the stack whole when the
separation can only come after apogee. To fly a
`.ork` file's staging from a program, start from the example
[`ork_two_stage.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/ork_two_stage.rs),
and see how such flights compare with OpenRocket's in [Against OpenRocket](#against-openrocket).
For a design of your own, start from the two-stage design
[`synthetic-two-stage-75mm-54mm.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/designs/synthetic-two-stage-75mm-54mm.json)
and the [worked example](#a-worked-example) below. The decision record is [ADR-074][adr-074].

## Ignition and separation

How motors light and a stage drops away, with a worked example.

### When a motor lights

Each motor in a [configuration](../glossary.md#configuration) has an `ignition`
([`Ignition`][ignition]). The flight's clock starts at launch ($t = 0$). Each motor burns on its own
clock from its ignition, so its thrust curve and its mass are its own curve shifted to that time.

| `ignition` | lights at | example in a design file |
|---|---|---|
| `launch` (the default) | $t = 0$ | nothing written |
| `time` | a time after launch | `"ignition": {"time": {"time_s": 4.0}}` |
| `burnout` | a delay after the motor in another mount burns out | `"ignition": {"burnout": {"mount": "booster-motor-mount", "delay_s": 1.0}}` |
| `separation` | a delay after the separation that drops the stages behind this motor's stage | `"ignition": {"separation": {"delay_s": 0.5}}` |
| `never` | never: it rides loaded, as a motor that fails to light does | `"ignition": "never"` |

**A design that says nothing lights every motor on the pad**, the sustainer's too, and the simulator
does not warn. For a staged flight, give the sustainer's motor its `ignition` and the flight a
`Separation`.

Before a motor lights it is **loaded**: its full propellant mass sits in the rocket, and it gives
no thrust. A motor that never lights is carried loaded to the ground. That happens when it is set
`never`, or when the burnout or separation it waits for never comes. Every ignition time known
before the flight is a [stop time](../glossary.md#stop-time). So is every point of each shifted
thrust curve. The integrator ends a step at a stop time, so no step starts a burn half way through
([Time integration](integration.md)). An ignition that waits on a
separation becomes a stop time when the separation fires. The design refuses:

- a burnout of a mount with no motor, or a chain of burnouts that comes back to the motor itself;
- more than 4,096 motors in one configuration, a motor in each tube of a cluster and each pod
  counted (`config::MAX_MOTORS`): the most one mount may hold, 64 pods with a cluster of 64 tubes
  in each ([the design model: the tree](design.md#the-tree));
- a separation ignition in the aft-most stage, which has nothing aft of it to separate;
- a time or delay that is negative or not a number.

### A motor lit after the apogee

A motor can light after the flight has passed its apogee: a sustainer's delay that runs past it,
a `time` set after it, or a `.ork` stage set to light late. HPR Sim flies it as any other: the
motor burns on its own clock, and the rocket goes where the thrust takes it. A rocket still nose
up climbs again; one that has turned over is driven sideways or down. What changes is what the
summary calls the top
([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)):

- **The apogee stays the first peak**, where the vertical speed first falls through zero.
  Recovery set for apogee fires there, before the motor lights.
- **The highest height counts the second climb.** From the first motor lit after the apogee on,
  the summary keeps the highest the rocket reached (`max_height_after_late_ignition_m`, found
  inside steps as a peak is), and the motor's index, ignition time and time since the apogee
  (`late_ignitions`). The flight's highest height, which the wind's and the weather profile's
  warnings read, takes it, as does `hpr mc`'s count of scattered flights past the profile's top.
  `hpr sim`'s scattered flights stop at their apogee, so its count can't see a second climb.
- **A warning names each such motor**, with its ignition time, the time since the apogee and how
  high the rocket went from there. Where that is above the apogee, it says the apogee reads low,
  the side that flatters a waiver's ceiling.

For example, the synthetic two-stage design, flown whole (its stages never part) off a 6 m
(20 ft) vertical rail in calm air, its sustainer's I175 set to light on a timer, peaks at
2,150 m (7,054 ft) at 17.0 s. Lit 0.5 s after that, still nose up, the I175 climbs it to
3,200 m (10,500 ft) at 32.0 s, above the apogee printed. The warning names the motor, `411I175-14A`, lit at 17.5 s, 0.5 s after the
apogee, and says the apogee reads low.

### Powered separation

A separation has a trigger and a stage boundary ([Recovery](recovery.md#separation)). It
fires at apogee, at a height on the way down, at a time, or at a motor's [ejection
delay](../glossary.md#ejection-delay). Now it can also fire a delay after a motor's burnout
(`Trigger::Burnout`).

When it fires, the simulator looks at the forward part, body 0, which keeps the nose:

- **If it still has a motor to burn**, it is a sustainer. That covers a motor burning now, one due
  to light at a known time, and one lit by this separation. The sustainer flies on in [six degrees
  of freedom](../glossary.md#6-dof-six-degrees-of-freedom), and the booster (body 1) descends
  under its own device.
- **If it has nothing to burn**, both parts descend under their devices, as before.

What the simulator refuses:

- **A booster still burning.** Its motors must have burned out, unless the separation is told it
  may drop one ([Dropped still burning](#a-booster-dropped-still-burning)). If the
  separation's time is known before the flight, building the `Simulation` returns the error.
  Otherwise `run` returns it when the separation fires, with no flight result.
- **A booster with nothing open at the split** (see *What it leaves out*, above). A device on the
  booster with `Trigger::Time { time_s: 0.0 }` and no
  [lag](recovery.md#triggers-lag-and-release) opens there, because a booster's devices
  act only once it flies on its own.
- **A separation on the rail.** It must come once the rocket has left the rail. One that comes sooner
  ends `run` with an error.
- **A separation that could never fire**, such as one timed from the burnout of the sustainer it
  lights.

**Why the state carries straight across.** The simulator's flight state is the motion of the nose
tip, not of the center of mass ([Rigid-body flight](flight.md)). The sustainer keeps the nose, so
the nose tip's position, velocity, attitude and rotation rate are all still right for it. What
changes is the rocket they belong to:

- **Mass.** The mass drops by exactly the booster's: its stages plus its spent motors. The center
  of mass and the inertia are the sustainer's own stages and motors.
- **Aerodynamics.** The simulator builds the sustainer's aerodynamics from the design cut after the
  stage boundary: the design with the booster's stages removed. It is an ordinary rocket with a
  nose and its own aft end, so its drag includes its own [base](../glossary.md#base-drag). Its
  [reference area](../glossary.md#reference-area) can be smaller than the stack's, since the widest
  body may have been the booster's. So a recorded coefficient such as `Sample::axial_coefficient`
  steps at the split even where the force doesn't.

The integrator restarts at the separation, because the mass steps there.

**Momentum.** Nothing pushes the parts apart. Write $m$ for a mass, $\mathbf{v}$ for the velocity of a
center of mass, and $s$, $b$ for the sustainer and the booster. The sustainer keeps the nose tip's
velocity $\mathbf{v}_O$ and rotation $\boldsymbol{\omega}$. The booster leaves with the velocity its own center of mass
already had, $\mathbf{v}_O + \boldsymbol{\omega} \times \mathbf{r}$, where $\mathbf{r}$ runs from the nose tip to that center. So the two momenta add
up to the stack's, $m\mathbf{v} = m_s\mathbf{v}_s + m_b\mathbf{v}_b$. A test checks this to 1e-9 of the stack's momentum
on a flight launched 10° off vertical, whose sustainer is not yet lit. With the sustainer burning,
$m\mathbf{v}$ is not simply additive: the center of mass also moves inside the body as propellant
burns. So the simulator makes no claim for that case.

**Events.** Along with the separation, the flight records an `Ignition` event for each motor lit
after launch. `Burnout` is recorded when no motor is burning or due to light at a known time. In
the example below that is 5.23 s only: the booster burned out at 1.73 s, but the sustainer was
already due. With a sustainer lit by its separation, whose time isn't known in advance, `Burnout`
is recorded twice, at the booster's burnout and at the sustainer's.

**What the result holds.** The flight's events and final sample are the sustainer's, from the pad
to its landing. [`FlightResult::bodies`][bodies] holds the booster's descent, and
[`FlightResult::landings`][landings] gives both landings, the sustainer's first.

### A worked example

The program
[`crates/hpr-sim/examples/two_stage.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/two_stage.rs)
flies a synthetic two-stage design. It has a 54 mm (2.1 in) sustainer on a 75 mm (3.0 in) booster. A J760 is in the
booster and an I175 in the sustainer. The stages come apart 0.5 s after the booster's burnout, and
the sustainer lights 1 s after it. The ignition names the booster by its **mount's id**, as the
design file does. The separation's trigger names it by its **index** among the placed motors, as
every trigger does, so the program looks that up:

```rust
sustainer_motor.ignition = Ignition::Burnout {
    mount: "booster-motor-mount".to_owned(),
    delay_s: 1.0,
};
```

```rust
let booster = simulation
    .assembly()
    .motors
    .iter()
    .position(|motor| motor.mount == "booster-motor-mount")
    .ok_or("no booster motor")?;
```

```rust
Device::new("booster tumble", tumble, Trigger::Time { time_s: 0.0 }).on_body(1),
```

```rust
.with_separation(Separation::new(
    Trigger::Burnout {
        motor: booster,
        delay_s: 0.5,
    },
    0,
))?;
```

The `0` is the stage boundary: the stages from the nose through stage 0 are the sustainer. Run it
with `cargo run --example two_stage -p fusionspace-hpr-sim`. It prints:

<!-- quote: crates/hpr-sim/examples/two_stage.output.txt -->
```text
A 54 mm sustainer on a 75 mm booster, J760 then I175, calm air
Not yet validated: see the Accuracy page before trusting these numbers.

event                   time (s)   CG height (m)   speed (m/s)   mass (kg)
liftoff                     0.00             0.5           0.0       2.480
rail exit                   0.20             6.3          61.0       2.410
separation                  2.23           636.8         339.8       1.904
sustainer lights            2.73           791.4         282.4       0.779
sustainer burnout           5.23          1772.0         386.1       0.550
apogee                     18.31          3059.5           0.1       0.550
parachute charge           18.31          3059.5           0.1       0.550
parachute opens            18.31          3059.5           0.1       0.550
sustainer lands           854.22             0.0           3.4       0.550

The booster (1.125 kg) leaves at 2.23 s and 636.5 m, tumbling. It peaks at 738.6 m at 5.10 s and lands at 46.87 s at 17.9 m/s.
issue #179: a booster dropped at a separation flies on as a point with only its devices' drag. A real one first coasts nose-first on its airframe's drag. As HPR Sim tumbles a design file's booster side-on from the split, its peak and drift likely read short. For a booster with nothing open at the split, see #354 (https://github.com/nrdptel/fusionspace-eridanus/issues/179)
issue #666: a booster, middle or parallel stage dropped at a separation flies on as a point, a mass under its own devices' drag alone. No log of a dropped part's flight has checked that flight. So its peak, its descent rate, and where and when it lands may each read high or low. #179 says which way its airframe's drag likely leans (https://github.com/nrdptel/fusionspace-eridanus/issues/666)
```

How to read it:

- **The split.** At 2.23 s the stack weighs 1.904 kg. The booster (its stage and a spent J760)
  takes 1.125 kg of that. The sustainer flies on at 1.904 − 1.125 = 0.779 kg, the mass shown when
  it lights. The booster starts at 636.5 m (2,088 ft) rather than 636.8 m (2,089 ft). That is because its own center of
  mass sits 0.3 m (0.98 ft) below the stack's.
- **The coast.** Between the separation and the ignition the sustainer coasts for half a second
  and slows from 339.8 to 282.4 m/s (1,115 to 927 ft/s). That is about 115 m/s², mostly drag, on a 0.78 kg rocket near
  Mach 1.
- **The burn.** The I175 burns for 2.5 s and the mass falls to 0.550 kg: the sustainer's
  structure and a spent motor.
- **Two landings.** The sustainer lands under its parachute at 3.4 m/s (11 ft/s). The booster tumbles from
  the split, climbs only 102 m (335 ft) more (to 738.6 m (2,423 ft)), and lands at 17.9 m/s (59 ft/s). That short climb comes
  from tumbling side-on from near Mach 1 at once, and is likely too short (see *What it leaves
  out*).
- **Two warnings.** The last two lines are the known issues of a booster flown on its own,
  [`separated_part_issue_warnings`](../api/hpr_sim/issues/fn.separated_part_issue_warnings.html)
  ([the separated parts' warnings](../VALIDATION.md#the-separated-parts-warnings)): #179, the
  airframe's drag left out, and #666, that no log has checked a dropped part's flight. These are
  the library's lines; `hpr sim` prints them as `warning: drag, issue #179:` and `warning: flight,
  issue #666:`.

These numbers are for a made-up rocket that no other program has flown, so nothing checks them
beyond the tests below.

## More stages and boosters

Three or more stages, dropped payloads, and boosters beside the core.

### Several separations

**A rocket of three stages or more flies, dropping its stages under power one after another, from
the tail forward.** At each split the stages behind it drop away and descend to their own
landing, and the rest flies on as a new sustainer. The simulator cuts that sustainer from the whole
design at the new boundary, as it cut the first. It carries the nose tip's state straight across,
as in [Powered separation](#powered-separation). This is checked against OpenRocket's three-stage
example, not against a real flight, and the dropped stages' own flights are not validated
([evidence row G13](../evidence.md#g13)). The
decision record is [ADR-160][adr-160] (several powered separations).

**How it is set.** `Simulation::with_separations` takes the separations in the order they fire.
`with_separation` is a list of one, and a flight with one separation flies as it did before, to the
bit.

- **The order.** Each separation's stage boundary is forward of the one before. Separation $k$
  makes body $k + 1$: the stages from its boundary back to the boundary before it, or back to the
  tail. Body 0 keeps the nose. On a three-stage rocket the booster is body 1 and the middle stage
  body 2 (`Separation::body_of` and `Separation::stages_of_body` give the numbering).
- **Each split hands the flight on.** With more than one separation, each must leave the body
  with the nose a motor still to burn.
- **A motor lit at a split stays lit at the next one.** A motor that an earlier separation lit
  counts as burning from that split when the next one fires. So take a middle stage whose motor
  the first split lit. If that motor has burnt out by the second split, the stage leaves with that
  motor's dry mass, not its loaded mass.
- **Where else the list goes.** The facade's
  [`FlightBuilder::separations`](../api/hpr/flight/struct.FlightBuilder.html#method.separations)
  takes the same list, and [`hpr::ork::separations`](../api/hpr/ork/fn.separations.html) makes it
  from a `.ork` configuration's stagings, from the tail forward.

**What is refused.**

- When the `Simulation` is built: boundaries that don't move forward, and separation times known
  before the flight that come in the other order. It also refuses more than one separation
  together with ejections, since a sustainer cut from the design doesn't track the ejected pieces.
- In flight, by name: with more than one separation, one that leaves nothing ahead of it to burn.
  It is refused since, once every body is a point mass, no sustainer is left to part. A separation
  that fires before the one listed ahead of it is refused too.
- Each dropped part must have a device open at its split, as a booster must.
- A `.ork` configuration is left out, with its reason, when a separation at or after apogee sits
  beside another. It is also left out when one comes before the separation behind it.

**A worked example: OpenRocket's three-stage example.** OpenRocket's *Three stage low power
rocket* drops its booster at the booster's burnout, as the middle stage lights. It drops the
middle stage at that stage's own burnout, as the sustainer lights. Each configuration is written
sustainer first: [A8-5; B6-0; B6-0] is an A8-5 in the sustainer above B6-0s in the middle stage
and the booster. `cargo xtask ork-flights` flies each configuration on OpenRocket's own thrust
curves, matched by their digests. $\Delta$ is HPR Sim less OpenRocket, in per cent of OpenRocket's,
from the report's unrounded heights. OpenRocket's apogee is rounded to the digits a simulated
apogee is known to ([Digits](../writing.md#digits)):

| motors | apogee, OpenRocket (m) | $\Delta$ apogee | $\Delta$ largest speed | separations, OpenRocket / HPR Sim (s) | notes |
|---|---:|---:|---:|---|---|
| A8-5, B6-0, B6-0 | 277 | −4.36% | −1.85% | 0.857 / 0.857; 1.714 / 1.714 | nothing deployed |
| C6-5, B6-0, B6-0 | 505 | −4.82% | −2.36% | 0.857 / 0.857; 1.714 / 1.714 | nothing deployed |
| C6-7, C6-0, C6-0 | 690 | −5.39% | −3.01% | 1.860 / 1.860; 3.720 / 3.720 | outside 5% |

How to read it:

- **The splits.** Both come at OpenRocket's times, to the 1 ms the report shows: at the booster's
  burnout, then at the middle stage's.
- **The apogee.** On the first two, OpenRocket's parachute opens before apogee, 0.45 s and 1.57 s
  early. So the apogee is held to OpenRocket's flight with nothing deployed, as for the clusters
  below. Against OpenRocket's own record those two read −4.23% and −2.96%. The third is outside the
  5% this page holds a flight to, on the low side
  ([why](#past-the-tolerance)).
- **The descent.** Flown with the file's own parachutes, the sustainer lands within 0.009% of
  OpenRocket's landing speed on each. Its flight time is −3.84%, −3.81% and −5.14% off
  OpenRocket's. The first two meet every descent target. The third misses the flight time's, 5%,
  since it falls from lower down
  ([Recovery](recovery.md#from-an-openrocket-file)).
- **The mass off the rod.** OpenRocket's recorded mass falls as if every motor of the booster's
  type burned from launch ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). From launch to
  rod clearance it drops 2.0000, 1.9998 and 2.9944 times as much as HPR Sim's: the count of such
  motors in each configuration. So HPR Sim reads 1.80% to 3.26% heavier as the rocket leaves the rod,
  though the launch masses agree within 0.06%. At that moment HPR Sim's stability margin is 0.039 to
  0.058 calibers shorter than OpenRocket's. That is about as much as HPR Sim's center of mass sits further
  aft, 0.043 to 0.062 calibers. Whether OpenRocket's light mass accounts for that is not sized.
- **With the curves `hpr sim` fetches.** The file holds no curves, so `hpr sim` fetches them from
  ThrustCurve.org ([Motors from ThrustCurve](../cli.md#motors-from-thrustcurveorg)). It takes
  the file that holds OpenRocket's curve for each motor's digest
  ([ADR-161](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0161-openrocket-curves-by-digest.md),
  OpenRocket's curves by digest). Those files moved the results little when they were last compared,
  before [ADR-491][adr-491] raised HPR Sim's base drag. The largest speeds were then within 0.06 percentage
  points of the ones on OpenRocket's own curves, and the apogees, flown with the file's
  parachutes, within 0.15 points. They haven't been compared since.
  Before HPR Sim kept a table of which ThrustCurve file holds each OpenRocket curve, the first
  configuration flew another A8 file. That file burns out 0.534 s after lighting where
  OpenRocket's burns 0.73 s. The configuration's largest speed read 5.7% high.

**What it leaves out.**

- The dropped middle stage's own flight, like the booster's. It is a point under its devices' drag,
  tumbling side-on from its split until a device of its own opens. So its peak and landing are
  rough
  ([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)).
- An unpowered separation after a powered one, such as a payload released after the stages: it
  is refused. A lone unpowered one flies only as
  [A payload dropped with nothing left to burn](#a-payload-dropped-with-nothing-left-to-burn)
  says.
- A motor lit by a separation can't time a later separation, since its burnout has no time
  before the flight. The `.ork` reader never lights a motor that way.

### A payload dropped with nothing left to burn

**When the split leaves nothing ahead of it to burn, every part flies on as
a point with only its own devices' drag. So `hpr sim` flies it only when the part that keeps the
nose has a device of its own open by then.** That is how a payload section usually leaves. The
booster's ejection charge pushes it off after the motor has burned out, sometimes before apogee,
and its parachute opens at once. No new physics is involved. Each part is a point mass under its
open devices, the descent model of [Recovery](recovery.md#separation), from the instant it
separates. This is how OpenRocket flies a descent (its technical documentation v13.05, §4.2.5).

- **The payload's device.** A `.ork` device set to `lowerstageseparation` opens on the split's
  own trigger, plus its delay. A payload whose device opens later, or that has none, would coast
  with no drag, so `hpr::ork::tumbling` refuses it by name. It is not tumbled instead: a finless
  payload on its own is unstable, and nothing measured says how it flies. To fly such a file, set
  one of the payload's devices to open at the split. In OpenRocket, that is its deployment event "Lower
  stage separation" with no delay.
- **A device that fired but waits out its lag.** The flight itself refuses a rising part parted
  before apogee whose device fired by the split but opens after its lag. The
  part would climb through the lag with no drag. A `.ork` never flies one, since the check above
  refuses its delay first. A Monte Carlo run's drawn deployment lag can make one. That flight
  fails by name and is counted ([Monte Carlo](../monte-carlo.md)). A device set for the part's own
  apogee leaves it to coast as before, which the check above refuses for the payload. A part
  parted by an ejection charge on the way up is refused the same way. A part already falling
  when it parts still falls with no drag through its device's lag. That is a smaller error, not
  refused, but the flight warns of [#354](https://github.com/nrdptel/fusionspace-eridanus/issues/354).
  So does any flight with a part that starts with nothing open. `hpr mc` reports only its nominal
  flight's warnings, so a drawn lag's isn't.
- **The booster** tumbles side-on from the split until its own device opens, as after a powered
  split. Its flight is not validated
  ([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179))
  ([evidence row G13](../evidence.md#g13)). Every flight that drops a booster
  warns of #179 and of [#666](https://github.com/nrdptel/fusionspace-eridanus/issues/666), that no
  log has checked a dropped part's flight
  ([the separated parts' warnings](../VALIDATION.md#the-separated-parts-warnings)).
- **Not measured:** a real payload whose parachute opens late would land later and further
  away; OpenRocket's record holds no such flight to compare with.
- **The flight's apogee** is the payload's own when the split comes before the stack's apogee.
  A dropped part can climb higher. The C6-3 example's booster, tumbling, peaks about 1 m (3 ft) above the
  payload. `hpr sim` says so in a note, as a waiver's height is the highest any part
  reaches.

**An example run.** OpenRocket's *Deployable payload* on a C6-3 drops its booster at the
charge, 4.85 s after launch. In HPR Sim's flight, from
`hpr sim "Deployable payload.ork" --config "[C6-3]" --accept-design-errors`, the stack is still
rising then. The flag is needed because the file's nose cone shoulder is drawn wider than its
tube's bore ([shoulders](design.md#surfaces-shoulders-and-the-exhaust)). The
payload's 10 in (0.254 m) parachute, set to `lowerstageseparation` in the file, opens at that
instant, so the payload climbs only a little more. The table below compares its apogee with
OpenRocket's, each measured from where its tool's flight starts.

**Against OpenRocket.** All six configurations of the *Deployable payload* and the *ARC payload
rocket* separate 0.007 to 0.17 s before OpenRocket's do, since HPR Sim starts a motor's delay at the
burn's end and OpenRocket at the thrust curve's last point ([Delays](motor.md#delays)). The payload's apogee is 0.47% to 3.13% below OpenRocket's
record, measured from where each tool's flight starts, and every descent meets the targets of
[Recovery](recovery.md#from-an-openrocket-file). Two of the six separate before apogee:

Each $\Delta$ is taken from the report's unrounded heights, so it can differ in the last digit from
the rounded ones.

| motors | split, OpenRocket / HPR Sim (s) | payload's apogee, OpenRocket / HPR Sim (m) | apogee $\Delta$ | coasting with no drag: OpenRocket's free payload / HPR Sim (m) | coasting $\Delta$ |
|---|---:|--:|---:|--:|---:|
| C6-3 | 4.86 / 4.85 | 233.2 / 228.9 | −1.86% | 258.5 / 261.4 | +1.13% |
| C6-5 | 6.86 / 6.85 | 265.3 / 257.8 | −2.83% | 266.6 / 258.4 | −3.07% |

The last two columns measure what the refusal avoids. OpenRocket's flight of the same rocket with
nothing deployed lets the payload fly on its own airframe. A coast with no drag puts the C6-3
payload 2.9 m (9.5 ft) above that. It puts it 3.2 m (10 ft) above HPR Sim's climb of the whole stack. The
[report's table](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#separations-with-nothing-left-to-burn)
has all six. The [M4.5g3 milestone](../decisions-and-roadmap.md#m4-5g3) shipped this; its
[decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0165-an-unpowered-separation-in-hpr-sim.md) has the reasoning.

### Boosters beside the core

**Boosters strapped beside the core, a [parallel stage](design.md#parallel-stages), burn with it
and drop at a separation of their own. From a `.ork`, they are flown on a rocket of one stage on the axis.** No new physics is involved. The stack flies whole until
the split. The split is a powered separation like any other
([Powered separation](#powered-separation)). The core flies on with its own shape and mass. The
boosters fly as a point with only their devices' drag, tumbling side-on from the split, as a
dropped booster does in the simulator. Their own flight after the split is not validated
([evidence row G13](../evidence.md#g13)). Their peak
and landing are likely too low and too close to the pad
([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)).

- **Which separation drops them.** A separation after stage $k$ drops every stage after $k$. So
  a parallel stage is dropped by the separation after the stage it hangs on, together with
  whatever hangs on it. A separation that would drop boosters hung on a stage the nose keeps
  together with an axial booster behind them is refused. Drop the axial booster first.
- **When they light.** In a `.ork` file, a booster's motor set to light `automatic`ally lights at
  launch when the boosters hang on the last axial stage. That is how OpenRocket lights them
  ([`.ork`: Delays and ignition](../format/ork.md#delays-and-ignition)).
- **Boosters with no motor stay on.** When no motor in the boosters lights, their separation at
  burnout or at the charge never comes. They ride to apogee and land with the core, as
  OpenRocket flies them.

**An example run.** OpenRocket's *Parallel booster staging*, one of the example designs
OpenRocket ships, has an I115W in its core and an E12-0 in each of two boosters. The file holds
no thrust curves, so `hpr sim` fetches them from ThrustCurve.org once
([Motors from ThrustCurve.org](../cli.md#motors-from-thrustcurveorg)). In configuration 1 both light at launch. From
`hpr sim "Parallel booster staging.ork" --config 1`, with its defaults (1.5 m (4.9 ft) rail, sea
level, calm air), the E12s burn out and fire their charges at 2.44 s, and the boosters drop away. The core burns
on to 3.51 s. In configuration 2 the boosters hold no motor and stay on. The table flies each
configuration under OpenRocket's stored conditions instead (a 1 m (3.3 ft) rod, at its launch site).

**Against OpenRocket.** Under OpenRocket's own stored conditions, from the
[flights report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md),
recovery as saved:

| motors | split (s), OpenRocket / HPR Sim | apogee, OpenRocket / HPR Sim (m) | apogee $\Delta$ | largest speed $\Delta$ |
|---|---|--:|---:|---:|
| I115W-10 and 2× E12-0 | 2.44 / 2.44 | 1,123.6 / 1,088.6 | −3.12% | −1.13% |
| I115W-10, boosters empty | none / none | 851.8 / 830.9 | −2.45% | −1.02% |

At rod clearance the masses agree to 0.7 g (0.06%) and the static margins to 0.003 caliber,
and both descents meet the targets of [Recovery](recovery.md#from-an-openrocket-file).
[M4.5m](../decisions-and-roadmap.md#m4-5m) shipped this; its decision record is
[ADR-171](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0171-a-parallel-stage-is-a-pod-set-that-separates.md).

### A booster dropped still burning

**A powered separation may drop a booster whose motors still burn, when it is told to. The
dropped part then flies with no thrust, so its flight leaves out the impulse those motors had
left.** This is how the simulator flies a `.ork` stage with motors in more than one mount.
OpenRocket 24.12 separates such a stage at its first motor's burnout, measured by a committed probe
([Delays and ignition](../format/ork.md#delays-and-ignition)). It drops the stage's other motors
still burning ([M4.5n](../decisions-and-roadmap.md#m4-5n), a stage's first burnout;
[ADR-172][adr-172]).

- **The opt-in.** `hpr_sim::Separation::drops_burning`, set by `Separation::dropping_burning()`,
  is off by default, and then the booster's motors must have burned out. On, a powered separation
  may drop a motor that has lit and still burns. A motor behind it still to light is refused
  either way, and so is any burning motor behind an unpowered separation. `hpr::ork::separation`
  sets it only for a staging the `.ork` reader marked `drops_burning`. The reader marks only
  a powered split at the stage's first `burnout`, or at the ignition above where that waits on this
  burnout, and only where another of the stage's mounts lights a motor. Powered means a motor ahead of
  it burns then, or lights then or later. It marks such a split even where the motors burn out
  together by their curves: `hpr mc` and `hpr sim`'s ranges stretch each mount's burn by its own
  factor, so with the burn time scattered one may burn on. A delay after that burnout counts too, though no
  probe has measured a delayed one. Such a split may drop only the stage's own other motors, and only
  those lit strictly before the split. A motor behind it lit at the split itself, or one burning in
  another stage behind, is refused. Any other split while a motor behind it burns (a time, an
  ignition, a charge) is still refused. Leaving its thrust out could leave out most of a motor. A
  motor lit by a charge among several mounts is refused by name: which fires its charge first is not
  measured.
- **What the flight leaves out.** A dropped part flies as a point with no thrust, as every
  dropped part does, with its mass at the split, propellant left included.
  `BodyFlight::impulse_left_n_s` gives the impulse its motors had left: each lit motor's curve
  total, less what it had given by the split. That thrust could have changed the part's speed by
  about that impulse over its mass, a little more as the propellant left burns away. It is 0 for
  every other part. A booster still burning would also push on the stage above it for as long as the two
  stay together, which the flight leaves out from the split on. In a scattered flight the motor dropped
  can be one lit late, with most of its impulse left. `hpr mc` notes that a flight may drop one, but no
  line says how much was left.
- **What `hpr sim` says.** It names the motors and gives the number. On the first configuration of
  OpenRocket's *Pods-\-powered with recovery deployment*, `[C6-7; B6-0; A3-4; A3-4]`, the booster
  drops at 0.860 s with both A3s still burning. Its flight as a point leaves out 0.509 N·s, as
  the report's
  [*Parts dropped still burning*](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#parts-dropped-still-burning)
  section gives it.

The sustainer's flight is not affected: it keeps no thrust from the dropped motors in either
program. The dropped booster's own flight is not validated
([#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179))
([evidence row G13](../evidence.md#g13)).

## Validation

How staging compares with OpenRocket's examples, and the tests that pin it.

### Against OpenRocket

**In short.** HPR Sim reads when each motor lights and when the stages come apart from an OpenRocket
`.ork` file. It flies OpenRocket's own two-stage, three-stage, cluster and air-start examples.
Of their 15 flights, 14 are within 5% of OpenRocket's in apogee, and all 15 in largest speed.
*Three stage low power rocket* on C6-7, C6-0, C6-0 is outside, 5.39% low in apogee
([why](#past-the-tolerance)). The
tolerance was written down before any of them was flown
([M1.9c milestone](../decisions-and-roadmap.md#m1-9c), decision record [ADR-076][adr-076]; the
three-stage example since [M4.5g2](../decisions-and-roadmap.md#m4-5g2), several separations).
Five apogees, three of the cluster's and two of the three-stage example's, are compared with
OpenRocket's flight with no parachute. Its parachute opened before apogee.

**What HPR Sim reads.** A `.ork` file says when each motor lights with a word and a delay
([Delays and ignition](../format/ork.md#delays-and-ignition)). It says when each stage drops away with
another ([When parachutes open and stages separate](../format/ork.md#when-parachutes-open-and-stages-separate)).
HPR Sim turns them into its own:

| the file says | HPR Sim flies |
|---|---|
| a motor lit at `launch`, or `automatic` in the bottom stage, plus a delay $d$ | lit at $t = d$: an air start when $d$ is not 0 |
| a motor lit at `burnout` of the stage below, plus $d$ | lit $d$ after the stage below's first burnout: the first of its motors to burn out, by each one's ignition and curve, in whichever mount ([ADR-172][adr-172]) |
| `ejectioncharge`, or `automatic` in a stage above | lit $d$ after the stage below's ejection charge, which fires its delay after its burn ends ([Delays](motor.md#delays)) |
| `never`; `burnout` or `ejectioncharge` in the bottom stage; `ejectioncharge` or `automatic` over a plugged motor; or a motor lit by one of these | never lit: carried loaded, with no thrust |
| a stage separating at `launch` plus a delay, at its motor's `ignition`, `burnout` or `ejection`, or at the `upperignition` of the stage above | a separation at that instant, plus its delay, if at that moment a motor ahead of it is burning or has yet to light (one that comes before the rocket leaves the rod is refused then: the flight ends with an error, [#231](https://github.com/nrdptel/fusionspace-eridanus/issues/231)) |
| a stage separating at `apogee`, or at a height on the way down (`altitudedescending`) | no separation: it belongs to the descent, which HPR Sim's flights of a `.ork` don't fly yet, so the configuration flies whole |

HPR Sim flies such a separation when it is powered. A motor ahead of it is then burning or has
yet to light, and no motor behind it is. A powered separation at its own stage's first `burnout`
may also drop the stage's other motors still burning. OpenRocket does the same
([Dropped still burning](#a-booster-dropped-still-burning)). A configuration with several flies them all, from the
tail forward ([Several separations](#several-separations)), as long as each is powered. An `apogee` or `altitudedescending` separation is left to
the descent only on the assumption that every motor is spent by apogee. `cargo xtask ork-flights`
checks that of every flight it reports. When flown, HPR Sim refuses a powered separation that fires
after a recovery device on the part with the nose has opened. A configuration it can't fly as
written is left out with its reason, never flown some other way:

- a separation at or after apogee beside another separation, and one that comes before the
  separation behind it ([Several separations](#several-separations));
- a separation with no motor ahead of it burning or yet to light when it fires, beside another
  separation. Alone, at a time known before the flight, it flies
  ([A dropped payload](#a-payload-dropped-with-nothing-left-to-burn)).
  The exception is when the part that keeps the nose would coast with no drag from it. A lone one
  at `apogee` or at a height on the way down can only come after apogee. So the climb is the whole
  stack's, as in OpenRocket;
- a separation while a motor behind it is still burning or yet to light. The exception is a
  powered one at its own stage's first `burnout`. It may drop the stage's own other motors still
  burning if they lit strictly before the split;
- a separation at a height on the way up (`altitudeascending`), which HPR Sim has no trigger for;
- a negative delay on a separation HPR Sim would fly;
- a motor lit:
  - at a word HPR Sim does not know, or by a stage below that holds no motor;
  - by the charge of a stage below with motors in more than one mount (which fires its charge
    first is not measured);
  - by the charge of a motor below that states no delay;
- a separation at the ignition of a motor that never lights, or at launch. One at launch is left out
  since HPR Sim's flight fires a separation only once the rocket is off the rod;
- a configuration in which no motor lights.

A motor set `never`, or lit by an event that never comes, flies unlit and loaded, as OpenRocket
flies it ([M2.2e10](../decisions-and-roadmap.md#m2-2e10), probed by
`validation/oracles/openrocket/unlit_motors.py`). Such a motor is one in the bottom stage lit at the
stage below's burnout or charge, or one lit by a plugged motor's charge. A stage that separates at the burnout or
charge of its own motor that never lights stays on. A stage below with no motor is still refused:
OpenRocket's reading of it has not been probed.

A cluster flies with a motor in every tube ([Clusters](design.md#clusters)).

**The tolerance.** A design is within when every configuration of it that HPR Sim flies has its
apogee and its largest speed within 5% of OpenRocket's. Where OpenRocket's parachute opened before
its apogee, which lowers it, the apogee is compared with OpenRocket's flight of the same
configuration with nothing deployed. OpenRocket's *record* is the set of flights OpenRocket 24.12
flew for this comparison, committed as
[`openrocket-flights.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-flights.json).
It holds the flight of the part that keeps the nose, so both numbers are the sustainer's.

**The result.** $\Delta$ is HPR Sim less OpenRocket, in per cent of OpenRocket's, from the report's
unrounded heights. OpenRocket's apogee is rounded to the digits a simulated apogee is known to
([Digits](../writing.md#digits)).

| OpenRocket's example | motors | apogee, OpenRocket (m) | $\Delta$ apogee | $\Delta$ largest speed | notes |
|---|---|---:|---:|---:|---|
| Two stage high power rocket | H148R-0, then H148R-0 | 678 | −3.87% | −1.73% | separates 1.535 s after launch in both |
| Two stage high power rocket | I357T-14, then I59WN-P | 1,380 | −2.92% | −1.30% | separates 1.515 s after launch in both |
| Three stage low power rocket | A8-5, B6-0, B6-0 | 277 | −4.36% | −1.85% | nothing deployed; separates 0.857 s and 1.714 s after launch in both |
| Three stage low power rocket | C6-5, B6-0, B6-0 | 505 | −4.82% | −2.36% | nothing deployed; separates 0.857 s and 1.714 s after launch in both |
| Three stage low power rocket | C6-7, C6-0, C6-0 | 690 | **−5.39%** | −3.01% | outside 5%; separates 1.860 s and 3.720 s after launch in both |
| Clustered motors | 4× A8-3 | 58.2 | −1.69% | −0.31% | |
| Clustered motors | 4× B4-4 | 143 | −3.19% | −0.86% | nothing deployed |
| Clustered motors | 4× C6-3 | 309 | −4.23% | −1.81% | nothing deployed; +5.56% against its parachute opening 2.59 s early |
| Clustered motors | 4× C6-5 | 309 | −4.23% | −1.81% | nothing deployed |
| Clustered motors | 4× C6-7 | 309 | −4.23% | −1.81% | |
| Airstart timing | 3× I211W-P and a K550W-P, all at launch | 1,320 | −1.24% | −0.16% | |
| Airstart timing | the three I211W lit at 1 s | 1,290 | −1.26% | −0.15% | |
| Airstart timing | at 2 s | 1,300 | −1.42% | −0.31% | |
| Airstart timing | at 4 s | 1,300 | −1.71% | −0.66% | |
| Airstart timing | at 6 s | 1,270 | −1.87% | −0.88% | |

<a id="past-the-tolerance"></a>**One flight is past the tolerance.** *Three stage low power rocket* on
C6-7, C6-0, C6-0 reads 5.39% below OpenRocket's apogee: 652 m (2,140 ft) against 690 m (2,260 ft). It read
1.48% below until HPR Sim's base drag changed ([ADR-491][adr-491]). A low apogee is the flattering
side for a waiver's ceiling: if OpenRocket is right, the rocket climbs higher than HPR Sim says. The largest
speed is 3.01% low, inside the tolerance.

The change is in the drag of the rocket's [flat base](aero.md#the-flat-base). HPR Sim now holds the
base's drag coefficient to measured bases, and one measured at full scale sets its low-speed value. Below
about Mach 0.5 that is higher than OpenRocket's. This rocket never passes Mach 0.39, so its whole climb is
on the higher side. HPR Sim also keeps the whole base's drag while a motor burns, as OpenRocket does.
Before, it took the motor case's area off, which had made up for some of the gap. The other 14 flights moved the same way,
and each now reads low. Nothing measured on this rocket says which program is nearer.

Flown once more with OpenRocket's base coefficient in HPR Sim, in a copy of the program that isn't kept, it reads
3.98% low. So the apogee gap of 5.39% splits three ways: 1.41 points from the coefficient, 2.50 points from keeping the
whole base while a motor burns, and 1.48 points that were there before.

The full report, with the stability margin, mass and center of mass at rod clearance, is
[`openrocket-flights.md`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md).
The test `a_two_stage_and_a_cluster_design_are_within_5_percent_of_openrocket` in
`xtask/src/ork_flights.rs` holds the flights to the tolerance in CI, and names the one that misses.

**A flight OpenRocket aborted is checked up to the abort.** OpenRocket stops its own flight of
*Pods-\-powered with recovery deployment*'s first configuration at 1.81 s ("Stage began to tumble
under thrust"). So it has no apogee to compare. Instead, `cargo xtask ork-flights` compares HPR Sim's
height and speed with OpenRocket's just after the separation and at OpenRocket's last row. It
needs the splits at one time and each value within 5%. Both separate at 0.86 s, where HPR Sim is
1.46% lower (22.12 m (72.6 ft) against 22.44 m (73.6 ft)) and 0.60% slower. At 1.81 s HPR Sim is 2.18% lower (83.2 m (273 ft)
against 85.0 m (279 ft)). It is 2.04% faster (78.4 m/s (257 ft/s) against 76.8 m/s (252 ft/s)). So the check is met
([the report's section](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#flights-openrocket-aborted);
[`.ork`: Flights OpenRocket aborted](../format/ork.md#flights-openrocket-aborted)). This is
weaker evidence than an apogee: two points on the way up, the second where OpenRocket's flight is
breaking up. When OpenRocket aborts is its own call, too: its probe of the same configuration
with nothing deployed aborts at 2.40 s, not 1.81 s. The sustainer's least static margin is −4.21
calibers at the split. In the record's conditions, a 0.15 m (0.49 ft) rod at 28.61° N with no wind, HPR Sim's
sustainer turns over at 2.05 s. From `hpr sim`'s defaults, a 1.5 m (4.9 ft) rail on the equator with no
wind, it turns over at about 3 s, still before its apogee. That launch tips it only in the plane its fins hold steady.
Lean the rail 0.1° and it turns over at about 2 s, under thrust
([evidence row G17](../evidence.md#g17)). `hpr sim` warns that the sustainer is unstable under
power and that its apogee is not a prediction
([Flight metrics: unstable under power](metrics.md#unstable-under-power);
[#335](https://github.com/nrdptel/fusionspace-eridanus/issues/335)).

**What is not settled.**

- On the first two-stage flight, OpenRocket's mass falls about twice as fast as HPR Sim's before the
  sustainer lights. It falls by 0.0823 kg against 0.0412 kg from launch to the end of the rod, as if both
  H148R motors lost propellant from launch. On the second, with two different motors, the masses
  agree to about 1 part in a million. The three-stage example shows the same fault. OpenRocket's
  drop to the end of the rod is 2.0000, 1.9998 and 2.9944 times HPR Sim's. That is the count of motors of the
  booster's type ([Several separations](#several-separations)). What that does to the apogee has
  not been sized ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)).
- HPR Sim's apogee is its center of mass's, which jumps forward at the split from the whole stack's
  to the sustainer's. Whether OpenRocket's altitude jumps the same way is not measured
  ([#187](https://github.com/nrdptel/fusionspace-eridanus/issues/187)). The jump is under 1.32 m (4.3 ft) on
  the two-stage flights, about 0.2% of the lower apogee.
- HPR Sim's descent of a separated part needs a recovery device on each part. So the climb's
  comparison tumbles the booster from the split and the sustainer from its apogee; neither acts on
  the climb, which flies no parachute. A second flight, for the
  [descent](recovery.md#from-an-openrocket-file), flies the file's own devices, each on its part
  ([ADR-159][adr-159], powered separation in `hpr sim`). The sustainer's landing speed is +0.00%
  off OpenRocket's on both configurations. Its flight time is −1.02% on the H148R-0 and H148R-0
  configuration and −1.30% on the I357T-14, then I59WN-P one. On the three-stage example it lands
  within 0.009% of OpenRocket's speed, and its flight time is −3.84%, −3.81% and −5.14% off. The
  descents of the booster and the middle stage are not compared: OpenRocket's record keeps only
  the sustainer's branch.

**Running it.** `cargo xtask ork-flights` flies them. It needs OpenRocket's jar and its motor
database, which `cargo xtask refs fetch` and the oracle scripts put in place. So CI checks the
committed report rather than flying it.

**Flying a `.ork` file's staging yourself.** The rocket a `.ork` configuration builds does not
carry its separations. The reader hands them over separately, as the configuration's `staging`
and `later_stagings` (`MotorConfiguration::stagings` gives them all, from the tail forward).
`hpr::ork::separations` turns them into the flight's separations. The program passes those to the
flight with `Simulation::with_separations`, or the facade's
[`FlightBuilder::separations`](../api/hpr/flight/struct.FlightBuilder.html#method.separations), along
with a recovery device on each part. For a configuration with one, `hpr::ork::separation`,
`Simulation::with_separation` and `FlightBuilder::separation` still take it alone. The example
[`ork_two_stage.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/ork_two_stage.rs)
does this for a made-up two-stage `.ork`: it tumbles the booster from the split and the
sustainer from its apogee. Run it with `cargo run --example ork_two_stage -p fusionspace-hpr`. For the
file's own parachutes and streamers instead,
[`hpr::ork::separated_recovery`](../api/hpr/ork/fn.separated_recovery.html) puts each on its part
and adds the tumbles a part needs. `hpr sim` flies a `.ork` that way
([Separation](../cli.md#separation)).

### Tests

In `crates/hpr-sim/src/staging.rs` and `crates/hpr-design/src/config.rs`:

- `serial_plan_timing_and_mass_step` ([Loft lesson L93](../decisions-and-roadmap.md#l93), a check
  carried over from this project's predecessor). The sustainer lights at the booster's burnout plus
  its delay, to 1e-12 s. The mass steps down by exactly the booster's, to 1e-12 of the mass, and
  holds until the sustainer lights. It also checks a sustainer whose separation never comes: it
  never lights, and it lands loaded.
- `a_sustainer_set_never_to_light_flies_as_a_motor_out` and
  `a_motor_set_never_to_light_stays_loaded`: a motor set `never` flies exactly as one whose only
  tube fails, carried loaded to the end. A motor lit by that motor's burnout never lights
  either. `a_sustainer_keeps_a_motor_set_never_to_light_through_the_separation`: a sustainer cut at
  a powered separation keeps it unlit.
- In `crates/hpr-io/src/ork/tests.rs`, `openrocket_flies_a_motor_whose_ignition_never_comes_unlit`
  holds OpenRocket's probe record, and `a_motor_waiting_on_one_that_never_lights_is_never_lit` the
  reader's chains and refusals.
- `apogee_separation_fires_in_flight_and_booster_flies_to_landing`
  ([Loft lesson L30](../decisions-and-roadmap.md#l30)): an apogee separation fires at the
  flight's own apogee, and a height separation where the flight crosses the height. Both bodies
  land, powered or not.
- `staged_events_come_in_order`: liftoff, rail exit, separation, ignition, burnout, apogee and
  landing, in that order. The burnout is recorded once at the sustainer's, or twice with a
  sustainer lit by its separation.
- `a_powered_separation_conserves_linear_momentum`: the two bodies' momenta add to the stack's,
  to 1e-9 of it, launched 10° off vertical.
- `an_air_start_lights_at_its_time_and_burns_on_its_own_clock`: a motor lit at 3 s, loaded until
  then, burns out at 3 s plus its burn time.
- `a_motor_lit_after_the_apogee_warns_and_its_second_climb_is_the_top`: the example above. The
  apogee is the unlit flight's, the late ignition is 0.5 s after it, the second climb is more than
  100 m (328 ft) above it and in the highest height, and the warning names the motor and its times. Lit at
  3 s, before the apogee, the same flight meets none.
- `a_sustainer_unstable_after_the_split_warns`: the serial plan's sustainer is stable, least at
  the split, and meets no warning; with its fins taken off, its margin falls below zero after the
  split and it warns of [#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670).
- `staging_refuses_what_it_cannot_fly`: a drag table or a drag model past a powered separation, and
  a separation timed while the booster burns. It also refuses a delay that is negative or not a
  number, and a booster with nothing open at the split. A separation that could never fire is
  refused, and so is a powered separation after the sustainer's canopy opened.
- `two_powered_separations_drop_the_booster_then_the_middle`: two splits at the booster's and the
  middle stage's burnouts, to 1e-9 s. At each, the mass steps by exactly the dropped part's, to
  1e-12 of the mass. The momenta add to the stack's, to 1e-9 of it. The booster is body 1,
  the middle stage body 2, both land, and the flight repeats to the bit.
  `a_motor_lit_by_the_first_separation_counts_from_it_at_the_second`: a middle stage lit at the
  first split leaves at the second with its motor's dry mass. A second split timed while that
  motor burns is refused. `several_separations_refuse_what_they_cannot_fly`: the refusals in
  [Several separations](#several-separations).
- `ignition_times_follow_their_events`, `bad_ignitions_are_refused`.
- `strap_on_boosters_burn_beside_the_sustainer_and_drop`: boosters lit at launch drop at their
  separation. The mass steps down by exactly their structure and spent motors. The core burns
  on and climbs higher than with the boosters carried to apogee.
  `a_separation_drops_only_what_hangs_together`: the refusal above, and the order that flies.
- `a_powered_separation_drops_a_burning_booster_only_when_told`: a powered separation set
  `dropping_burning` drops a booster still burning. The booster's `impulse_left_n_s` is its
  curve's total less what it had given by the split, to 1e-12 of it. A separation that is not
  set, is unpowered, or has a motor behind still to light is refused. In `crates/hpr-io/src/ork/tests.rs`,
  `a_stage_in_several_mounts_burns_out_first_where_its_motors_say` holds the reader's first
  burnout and its refusals.

[adr-074]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0074-ignition-times-and-powered-staging-the-sustainer.md
[adr-076]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0076-a-ork-files-ignitions-and-one-powered-separation.md
[adr-491]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md
[adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md
[adr-159]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0159-a-powered-separation-in-hpr-sim.md
[adr-160]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0160-several-powered-separations.md
[ignition]: ../api/hpr_design/config/enum.Ignition.html
[bodies]: ../api/hpr_sim/flight/struct.FlightResult.html#structfield.bodies
[landings]: ../api/hpr_sim/flight/struct.FlightResult.html#method.landings
