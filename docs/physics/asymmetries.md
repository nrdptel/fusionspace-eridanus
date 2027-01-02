# A rocket built a little off

This page covers four small build errors a flight can carry, what each does, how to fly it, and how
far to trust the answer. No flight checks it yet: it is compared with another simulator only.

## In short

- **What it models:** a motor's thrust leaning, its thrust moved off the rocket's axis, a stage's center of
  gravity off the axis, and each fin's angle error. Other texts call the first *thrust misalignment* and
  the last *fin misalignment*. The thrust and fin errors are zero unless you
  give them. A center of gravity off the axis is also flown when the design draws one: a launch lug
  or a rail button moves it a little. `hpr sim` then warns of issue
  [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219). `hpr mc` scatters all four.
- **Sources:** Barrowman (1967) for a fin's force at its own angle, checked against NACA Report 1307
  (1957). The forces and moments of a shifted thrust line are plain mechanics. The problem's classic
  text is Rosser, Newton and Gross (1947).
- **How well it is validated:** against RocketPy, another simulator, on thirteen of its example rockets
  in still air, up to about Mach 1. On HPR Sim's own normal force, the one you fly, the landing's
  move is within 6% of RocketPy's with a crooked or offset thrust line or an off-center center of
  gravity, and within 30% with one turned fin. With both codes on RocketPy's normal force, those are
  within 0.9% and 20% ([why](#how-it-was-checked)). No flight checks any of it: no hobby
  flight with a known build error was found.
- **What it leaves out:** a fin's extra drag and its stall, wrong angles on a
  [pod](../glossary.md#pod)'s fins and on tube fins, and a bent airframe. No hobby maker we
  searched publishes a size for any of these errors, so the sizes to fly are estimates. The thrust line's
  come from tolerances and a few reported motor tests, the center of gravity's from tolerances, and
  the fins' from how logged rockets rolled.

## Why it matters

A rocket the same all round, flown straight up in still air, comes back down beside its pad. A real
one never does. Its motor pushes a little to one side of its center of gravity, and the rocket turns
a few degrees off its aim while the motor burns. It then coasts along that line.

Leaving these errors out makes a flight look better than it will be. The spread of landings reads too
small, and the angle of attack just off the rail too low. So a landing area drawn from flights with
no build errors is too small.

Straight up in still air, the landing also reads too near the pad and the apogee a little high. Off a
tilted rail or in wind, one error can move either of them either way. It depends on which way the
rocket is turned. A crooked motor can even stand a tilted rocket up, so that it peaks higher and lands
nearer. An apogee that reads high is the safe side for a waiver, and the wrong side for a height goal.

How much does each error move? The table is over thirteen rockets built from RocketPy's examples, each
on its own rail in still air. The rail has no friction, and the drag coefficient is held at 0.5. Most of the rails lean. Each figure is the middle rocket's, then the
least and the most.

| error | turn of the path at burnout | landing point's move, share of the apogee | apogee's change |
|---|---:|---:|---:|
| thrust line 1 mm (0.04 in) off the axis | 1.09° (0.36 to 2.99°) | 5.0% (1.3 to 8.2%) | 0.20% (−0.11 to 1.47%) |
| thrust tilted 0.1° off the axis | 1.50° (0.77 to 3.59°) | 6.8% (2.7 to 12.1%) | 0.20% (−0.36 to 1.70%) |
| center of gravity 1 mm (0.04 in) off the axis | 1.04° (0.35 to 2.90°) | 4.6% (1.2 to 7.5%) | −0.23% (−1.80 to 0.00%) |
| fins turned up to 0.25°, all to one side | 1.22° (0.41 to 2.36°) | 6.0% (2.5 to 13.0%) | −0.67% (−1.58 to −0.04%) |
| one fin turned 0.25° | 0.30° (0.20 to 0.62°) | 1.3% (0.6 to 2.1%) | −0.13% (−0.39 to −0.01%) |

"All to one side" turns each fin by its share, so that the pushes add up and
the rocket doesn't spin. The errors point one way, so on a leaning rail the first two mostly stood
the rocket up. The figures are from [the comparison with RocketPy][report], on HPR Sim's own normal
force.

## How each error turns the rocket

### The thrust line

A motor's thrust should run along the rocket's axis, through its center of gravity. Give it a
sideways offset and it pushes with a lever arm. Give it a tilt, and the lever arm is the tilt times
the distance from the nozzle to the center of gravity. Either way the rocket feels a steady turning
moment while the motor burns.

The rocket's fins push back. So it settles at the [angle of attack](../glossary.md#angle-of-attack)
where the two moments balance. Here $T$ is the thrust and $\varepsilon$ its offset, $q$ the
[dynamic pressure](../glossary.md#dynamic-pressure) and $A$ the
[reference area](../glossary.md#reference-area). Then $C_{N\alpha}$ is the
[normal-force](../glossary.md#normal-force) slope and $\ell$ the distance from the center of gravity
back to the [center of pressure](../glossary.md#center-of-pressure-cp):

$$
\alpha = \frac{T \varepsilon}{q A C_{N\alpha} \ell}
$$

**An example.** Take the 81 mm (3.2 in) [Valetudo][valetudo], one of RocketPy's example rockets. Its
motor pushes with 400 N (90 lbf), 1 mm (0.04 in) off the axis. The moment is
$400 \times 0.001 = 0.4\,\mathrm{N{\cdot}m}$. Its reference area is 0.00514 m², its slope 6.4 per radian at low speed,
and its center of pressure 0.24 m (9.4 in) behind its loaded center of gravity. At 100 m/s (328 ft/s)
in air of 1.225 kg/m³, $q$ is 6,125 Pa. The fins' push back, per radian, is
$6{,}125 \times 0.00514 \times 6.4 \times 0.24$. That is $48.4\,\mathrm{N{\cdot}m}$. The rocket settles at
$0.4 / 48.4 = 0.0083\,\mathrm{rad}$, or 0.5°.

At 30 m/s (98 ft/s), just off the rail, the same sum gives 5°. The rocket has no time to reach it,
but it starts to turn. So much of the turn comes early. In [one worked
example](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-thrust-misalignment.md)
half of it was in place 1 s after the rail. A faster rail exit
helps, just as it does in wind.

### The center of gravity

A center of gravity to one side does the same thing. The thrust still runs down the axis, so it now
passes beside the center of gravity instead of through it. A center of gravity a little to the left
turns the rocket as a thrust line as far to the right does.

One thing differs. Drag also acts along the axis, and it pushes the other way. So the turning moment
is the offset times the thrust less the drag. After burnout only drag is left. Then the rocket coasts
at a small steady angle, with $C_A$ the axial force coefficient:

$$
\alpha = \frac{C_A \varepsilon}{C_{N\alpha} \ell}
$$

With the motor spent, the example's center of pressure is 0.33 m (13 in) behind its center of gravity.
So with $C_A = 0.5$ and the slope and offset above, the angle is 0.0002 rad, or 0.01°. It is too small
to see.

### The fins

A fin glued on at an angle lifts sideways, even when the rocket flies straight. Turn every fin the
same way and the sideways forces cancel: only a [spin](aero.md#roll-forcing-and-damping) is left.
Turn one fin alone and both are left: a push on the tail, and a spin.

The push grows with the dynamic pressure, and so does the fins' push back. So below about Mach 0.8 a wrong
fin holds the rocket at about the same angle of attack at any speed. It doesn't fade as the rocket speeds up, and it
goes on after burnout. On the example above, one fin 0.25° off settles the loaded rocket at about
0.4° if it doesn't spin, and at about 0.3° once the motor is spent.

A spin helps. As the rocket turns, the push turns with it, and the sideways effects cancel over each
turn. That goes for a crooked motor too. So scattering the fins as well as the motor can give a
*smaller* spread of landings than the motor alone. For a landing area, fly it both ways and take the
larger.

## Flying one

### In a Monte Carlo run

`hpr mc` draws a new set of errors for every flight. Each option takes one standard deviation:

- `--thrust-tilt-sd`, in degrees: the thrust's tilt along each of the two cross axes. Each motor gets
  its own, a cluster's one by one.
- `--thrust-offset-sd`, in meters: the thrust line's offset along each cross axis. It is drawn for
  each motor too.
- `--cg-lateral-sd`, in meters: the center of gravity's offset along each cross axis, without motors.
  Each stage gets its own.
- `--fin-angle-sd`, in degrees: each fin's own angle error, for every flat fin on the airframe.

Each cross axis gets its own draw. So the size of a drawn tilt or offset averages 1.25 times the
number you give, and its direction is even all round.
For a carefully built rocket, start with `--thrust-tilt-sd 0.1 --cg-lateral-sd 0.0003`.
[Build errors](../monte-carlo.md#build-errors) has a table of starting values for all four, and says
where they come from.

### In one flight

From Rust, give a flight the exact errors:

```rust,ignore
use hpr::Flight;
use hpr::hpr_sim::{Asymmetries, FinMisalignment, ThrustMisalignment};

let flight = Flight::builder(&rocket, &environment, 1.8)
    .asymmetries(Asymmetries {
        // One entry for each motor: tilted 0.1° toward the body's x axis, and not moved.
        thrust: vec![ThrustMisalignment {
            tilt_rad: [0.1_f64.to_radians(), 0.0],
            offset_m: [0.0, 0.0],
        }],
        // One angle for each fin, in the design's order; the set's id is the design's.
        fins: vec![FinMisalignment {
            fin_set: "fins".to_owned(),
            incidence_rad: vec![0.25_f64.to_radians(), 0.0, 0.0],
            slope_per_rad: vec![],
        }],
    })
    .fly()?;
```

A center of gravity off the axis belongs to the design, as a stage's `cg_xy_m`
[override](design.md#overrides). So `hpr sim` flies one given in a design's `.json`. Neither `hpr sim`
nor Python's `Flight` takes a thrust or fin error yet. Python's
[`MonteCarlo`](../python.md#monte-carlo) scatters all four, as `hpr mc` does.

A fin set can also be given its own force slope against Mach number (`slope_per_rad`), measured or from
another program. The set's roll then changes in the same proportion, a spin's damping included. So with
one fin set the spin settles where it did. Left empty, as above, it flies HPR Sim's own.

A flight refuses a tilt over 15°, or a fin at over 15° with its set's cant counted, as a slip of
units. It also refuses a list that doesn't match the rocket's motors or fins. A flight given another
program's thrust history takes no thrust error, since that history is the whole rocket's thrust and
not one motor's.

## The model

Everything here is in the [body frame](frames.md): origin at the nose tip, $z_B$ toward the nose,
$x_B$ and $y_B$ across.

### Thrust

Motor $k$'s thrust $T_k$ runs along $\hat u_k$ through the point $\mathbf{n}_k + \mathbf{e}_k$. Here
$\mathbf{n}_k$ is the center of its nozzle exit, $\mathbf{e}_k$ the offset and
$(\delta_x, \delta_y)$ the tilt, of size $\delta$:

$$
\begin{aligned}
s &= \frac{\sin\delta}{\delta} \\
\hat u_k &= (s\,\delta_x,\ s\,\delta_y,\ \cos\delta) \\
\mathbf{T} &= \sum_k T_k \hat u_k \\
\mathbf{M}_T &= \sum_k (\mathbf{n}_k + \mathbf{e}_k) \times T_k \hat u_k
\end{aligned}
$$

The moment is about the nose tip. The equations of motion then take it to the center of mass, as they
take every other force ([Rigid-body flight](flight.md#equations-of-motion)). RocketPy's thrust
eccentricity is the same moment with no tilt.

The terms for the gas flowing down the motor keep the nozzle's drawn place. They change by about the
offset over the nozzle's distance from the center of mass: 0.2% for 1 mm (0.04 in) on a nozzle 0.5 m
(1.6 ft) back.

### Fins

Fin $k$ of $N$ stands at $\theta_k = \theta_0 + 2\pi k/N$ from $x_B$ toward $y_B$. It is set at
$\delta_k$ beyond the [cant](../glossary.md#cant) the design gives its set. It then lifts as if it met
the air at that angle (Barrowman 1967, §3.13). The force is along its own normal,
$\hat t_k = (-\sin\theta_k, \cos\theta_k, 0)$. Over the set:

$$
\begin{aligned}
\mathbf{F} &= -q A\, C_{N\alpha 1} K \cos\alpha \sum_k \delta_k \hat t_k \\
M_z &= -q A d\, C_{l\delta} \cos\alpha \sum_k \delta_k
\end{aligned}
$$

The force acts at the set's center of pressure.
$C_{N\alpha 1}$ is one fin's slope and $K$ its interference factor. Both are the ones the set's
[normal force](aero.md) uses, and for five or more fins they include the set's cut for crowding. $d$ is
the reference diameter. $C_{l\delta}$ is the one-fin roll forcing that a cant uses
([Roll: forcing and damping](aero.md#roll-forcing-and-damping)). Two or more fins all turned alike
give no force and the cant's own roll.

**How good is the factor $K$?** The body boosts a fin's lift by one amount when the whole rocket
pitches, and by another when only the fin turns. This model uses the first for both, as RocketPy
does. NACA Report 1307 gives both in [slender-body theory](../glossary.md#slender-body-theory)
(equations 14, 19 and 33). There the lift of a turned fin, summed over the fin and the body beside it, is 0% to 3.7% less than this model's. The
gap is largest where the body's radius is about a third of the distance from the axis to the fin's
tip. So the push reads up to 3.8% high: the cautious side.

**Do the other fins matter?** A turned fin changes the air its neighbors meet, and they push too. That is
already counted. Pitching the whole rocket is the same as turning each fin by its share of the pitch
angle. So one fin's net push, its neighbors' part included, follows from the whole set's normal
force. With five to eight fins it takes the same cut for crowding. The same holds for the roll and a
cant.

**How fast does it spin?** One fin off also spins the rocket, and the fins damp the spin. A spinning
fin's tip meets the air faster than its root. HPR Sim adds that up along the span, as Barrowman does,
and takes his factor for the body beside a spinning fin.

RocketPy, given its fins one by one, takes the air at one point of each fin, and the body's smaller
factor for a turned fin. On the thirteen rockets here that damps 26% to 32% less. So RocketPy's rocket
spins faster, and its push is spread round sooner.

Neither is settled for a hobby rocket: below Mach 1.5, measurements put Barrowman's damping
[too high](aero.md#roll-forcing-and-damping). A slower spin leaves the push on one side for
longer. So too high is the cautious side for a landing area on 12 of the 13 rockets here. On the other, NDRT
2020's, Barrowman's damping lands it a little nearer the pad.

### What is left out

- **Drag.** A fin at an angle drags a little more. That grows with the square of the angle, so at a
  fraction of a degree it is far below the drag's own uncertainty.
- **Stall.** A fin's own angle lifts in proportion, however large, on top of what the set lifts at the
  rocket's angle of attack. [The curve through the stall](aero.md#fins-at-large-angles) that the set
  follows is not asked at the turned fin's own angle. Below a degree the two differ little, and just
  off the rail in a wind, where the set is steep, a turned fin's push is less sure.
- **A pod's fins and tube fins.** A flight refuses an error on them.
- **A bent airframe,** loose couplers and flexing.
- **The burn's own drift.** A real thrust line wanders as the nozzle wears. This one is fixed.
- **Rail loads.** While the rocket is on the rail, the rail holds the turning moment. The friction
  that causes is counted only for the sideways force.

## How it was checked

**By hand.** Tests pin the force and moment of a shifted thrust line and of turned fins to their
closed forms. They also pin three identities. Fins all turned alike fly as the same cant. A center of
gravity off to one side turns the rocket as a thrust line off to the other. With every error at zero,
a flight is the same as one given none, bit for bit.

**Against RocketPy.** Its thirteen example rockets fly in still air as drawn, then with one error at a time.
Both codes hold the drag coefficient at 0.5, so the drag can't differ between them.
What is compared is how far the error moves the apogee's height, the apogee's place and the landing.
The bar on each move was set before HPR Sim flew any of them: 5% of RocketPy's move, or 0.1% of the
apogee where that is larger. It is held with both codes on RocketPy's normal force, so that their
stability is the same:

| error | flights inside every bar | landing, largest difference | on HPR Sim's own normal force |
|---|---|---:|---:|
| thrust line 1 mm (0.04 in) off the axis | 13 of 13 | 0.6% | 5.9% |
| thrust tilted 0.1° off the axis | 13 of 13 | 0.9% | 5.7% |
| center of gravity 1 mm (0.04 in) off the axis | 13 of 13 | 0.7% | 5.1% |
| fins turned up to 0.25°, all to one side | 11 of 13 | 6.1% | 4.7% |
| one fin turned 0.25° | 8 of 13 | 15.5% | 20.7% |

58 of the 65 flights are inside every bar. With the thrust line or the center of gravity off, the
landing moves within 0.9% of what it moves in RocketPy, and with a turned fin within 20%. On HPR Sim's own normal force those are 6% and 30%. The other 7 flights are past 13 bars, all with
a turned fin. The codes treat a turned fin differently in two known ways:

- **Its push.** Even on RocketPy's normal force, HPR Sim turns a fin with its own force
  slope. Below Mach 0.8 the two slopes are the same, but for Juno III, whose fins RocketPy gives an
  airfoil's lift. Near Mach 1 they part.
- **The spin's damping,** as [above](#fins).

Take those two away and every miss goes. All 26 flights with a turned fin were flown again without them:
HPR Sim with RocketPy's slope for the fin, and RocketPy with Barrowman's damping where the rocket
spins, with one fin turned. All 26 are inside every bar. The apogee's place and the landing then move within
0.9% of what they move in RocketPy.

The apogee's height closes less well. HPR Sim's rocket loses more of it than RocketPy's on all 26, by
0.02 m (0.07 ft) to 1.84 m (6.0 ft). That is at most half of the bar and 0.05% of the apogee, and why isn't known.

The apogee's height is held loosely. RocketPy's own change in it is always under 2% of the apogee, so
the bar there is always the 0.1%. On 13 of the 65 flights that is larger than the change itself. The
places of the apogee and the landing are the real test. One fin's is the weakest, since its moves are
the smallest. The 0.1% sets every bar there too, and is as much as 16% of a landing's move.

[The report][report] has every flight, and `cargo xtask asymmetries --check` flies them again in CI.

**Which way it errs.** One test flies Valetudo straight up in still air with each error scattered
alone. Every flight must peak lower than the one flown as drawn, and the landings must average at
least 2 m (7 ft) farther out. Another flies it off a tilted rail in wind, with the wind and the rail
scattered. Scattering the motor's tilt as well must draw a larger landing area. So leaving the
motor's tilt out flatters the landing area, and a change that hid any of the four would fail a test.

**Not checked.** No hobby flight with a measured build error was found. Larger rockets' thrust lines
have been measured, such as four of NASA's Aerobee 150 sounding rockets, spun and flown past Mach 3
in the 1960s. [Evidence row G15](../evidence.md#g15) lists the searches.

### Sources

- J. S. Barrowman, *The Practical Calculation of the Aerodynamic Characteristics of Slender Finned
  Vehicles*, M.S. thesis, Catholic University of America, 1967, §3.13 and §3.33.
- W. C. Pitts, J. N. Nielsen and G. E. Kaattari, *Lift and Center of Pressure of Wing-Body-Tail
  Combinations at Subsonic, Transonic, and Supersonic Speeds*, NACA Report 1307, 1957.
- J. B. Rosser, R. R. Newton and G. L. Gross, *Mathematical Theory of Rocket Flight*, McGraw-Hill,
  1947, chapter III.

[valetudo]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/designs/rocketpy-valetudo.json
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/asymmetries.md
