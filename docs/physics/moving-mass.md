# Moving mass

See what ballast or a payload sliding along the airframe during flight does to your rocket's center
of mass, stability margin and flight.

## In short

- **What it models:** a part carried inside the airframe, such as ballast or a payload, sliding
  along the rocket's axis in flight on a trigger. The rocket's
  [center of mass](../glossary.md#center-of-gravity-cg) and inertia follow the part, and so do
  the equations of motion. Use it to see what a payload that moves, or ballast moved on purpose,
  does to the [stability margin](../glossary.md#stability-margin) and the flight. The model was
  added in [the moving-mass milestone](../decisions-and-roadmap.md#m1-12a).
- **Sources:** the [parallel-axis theorem](../glossary.md#parallel-axis-theorem) and the kinetics
  of a system of particles, from Meriam and Kraige's *Engineering Mechanics: Dynamics*. Both are
  applied to the equations of motion on [Rigid-body flight](flight.md). The cycloidal motion of
  cam design is from Norton's *Design of Machinery*.
- **How well it is validated:** against exact answers only. No other simulator or real flight has
  been compared with it. The mass properties match a hand calculation to 1e-15, and the static
  margin to 1e-12 [calibers](../glossary.md#caliber). In free flight with nothing acting
  on the rocket, its angular momentum is kept to 7e-12 of itself and its center's velocity to
  3e-12 m/s.
- **What it leaves out:** a mass that leaves the rocket, which is
  [Released mass](released-mass.md). A shift can't come in a flight that also separates, ejects
  pieces or releases a mass, or before the rocket leaves the rail. A part can't move across the
  axis or turn, and the shock of it hitting a stop isn't modeled. The motion's shape is a choice
  made here, not something a source gives for rockets.

## The model

How a shift is described, and what it changes.

### Describing a shift

A `MassShift` names the part, how far it moves, how long it takes, and when it starts:

| field | meaning |
|---|---|
| `trigger` | when it starts: the same triggers a parachute has (apogee, a height on the way down, a time after launch, a motor's burnout or delay) |
| `component` | the `id` of the internal component that moves; everything inside it moves too |
| `travel_m` | how far along the axis, in meters: positive toward the tail, negative toward the nose |
| `duration_s` | how long the move takes, in seconds: at least 0.01 s |

For example, this code slides a part with the id `ballast` 0.3 m (0.98 ft) toward the tail over 1 s,
starting 5 s after launch:

```rust,ignore
let simulation = simulation.with_shifts(vec![MassShift::new(
    Trigger::Time { time_s: 5.0 },
    "ballast",
    0.3,
    1.0,
)])?;
let flight = simulation.run(&mut ())?;
```

The part is any internal component of your design, such as a mass component. Each shift that
starts is recorded as an `EventKind::Shift` event. `Simulation::mass_properties(flight, t)` gives
the mass, center of mass and inertia the flight had at any time.

Shifts of one part add up. The simulator can't know before the flight which triggers will fire.
So it adds all of a part's moves toward the nose, and separately all of its moves toward the tail.
It refuses either total that would take the part out of the component that holds it. A part the
design already places partly outside its holder can go as far as it already reaches. A weight in
a nose cone's shoulder is one.

Some parts can't move, and the simulator says which rule a refused one breaks:

- a body component, or a part on the outside of the airframe;
- a part holding a motor, since the motor would not go with it;
- a part inside another part that moves;
- a part in a stage that carries an added mass, which isn't flown yet;
- one tube of a [cluster](../glossary.md#cluster);
- a part covered by a mass [override](../glossary.md#override) on its stage, or by one on a
  component around it that covers what that component holds. The override doesn't say how much
  of that mass is the part's.

A flight with a separation or ejections can't have shifts yet. A shift can't start before the
rocket leaves the rail either. The rail has no stop at its foot. So a part thrown toward the tail
on the pad could push the rocket up the rail and leave it hanging there. The simulator stops the
flight with an error if one would. A shift timed close to the rail exit can therefore fly in one
flight and stop another that leaves the rail later. Time it from the burnout or the apogee instead.

**The motion.** A part doesn't jump from one place to the next. It follows a cycloid, the curve a
cam designer calls cycloidal motion. It starts at rest, speeds up, and slows to rest again. Its
acceleration is zero at both ends, so neither its speed nor its acceleration jumps. With $\tau$ the
fraction of the move's time gone, the part is $s(\tau)$ of the way along:

$$
s(\tau) = \tau - \frac{\sin(2\pi\tau)}{2\pi}, \qquad 0 \le \tau \le 1
$$

At $\tau = \tfrac12$ it is exactly halfway, moving fastest, at twice the average speed. Its acceleration
peaks at $2\pi \times \text{travel}/T^2$ for a move taking $T$. A move shorter than 10 ms is refused. The peak
there is 63 km/s² for each meter of travel, closer to an impact than a motion.

The move's time is cut into 16 equal parts by [stop times](../glossary.md#stop-time), so the
integrator takes at least 16 steps across it. That matters with fixed-step
[RK4](../glossary.md#dormand-prince-and-rk4): a 10 ms step would otherwise take a 10 ms move in one
step.

### What the rocket's mass properties do

Moving a part inside the rocket doesn't change the rocket's mass. It moves the center of mass
the same way as the part, by the part's share of the mass. With $M$ the rocket's mass, $m$ the
part's and $\Delta$ how far it has moved:

$$
\text{center of mass moves by}\quad \frac{m\,\Delta}{M}
$$

The inertia changes as well. The simulator takes the part's contribution out where it was and puts
it back where it is, both about the new center of mass. It uses the parallel-axis theorem. The part's own
inertia about its own center goes with it unchanged. Write $\mathbf{c}_0$ for the part's center where the
design puts it and $\boldsymbol{\delta}$ for the move. $\mathbf{cg}_{\mathrm{new}}$ is the rocket's new center and $I_{\mathrm{new}}$ its inertia
about that center. $I_{\mathrm{was}}$ is the rocket's inertia with the part where it was, taken
about $\mathbf{cg}_{\mathrm{new}}$. With $E$ the unit matrix, $J(\mathbf{v}) = \lvert\mathbf{v}\rvert^2 E - \mathbf{v}\mathbf{v}^{\mathrm{T}}$:

$$
\begin{aligned}
I_{\mathrm{new}} &= I_{\mathrm{was}} \\
&\quad + m\,J(\mathbf{c}_0 + \boldsymbol{\delta} - \mathbf{cg}_{\mathrm{new}}) \\
&\quad - m\,J(\mathbf{c}_0 - \mathbf{cg}_{\mathrm{new}})
\end{aligned}
$$

As a check by hand, think of the rocket as two bodies: the part and everything else. About the
center of mass, the rocket's inertia is the sum of the two bodies' own inertias plus $\mu\,J(\mathbf{L})$. Here $\mu = m(M - m)/M$ is the
reduced mass and $\mathbf{L}$ is the line from the rest's center to the part's. Moving the part changes
only $\mathbf{L}$. The tests check the simulator's inertia against this formula.

**The stability margin.** The static margin is the distance from the center of mass back to the
[center of pressure](../glossary.md#center-of-pressure-cp). It's in calibers of the rocket's diameter
$d$ ([Flight metrics: stability margins](metrics.md#stability-margins)). It takes the center of
pressure with the air along the axis at Mach 0, which doesn't depend on where the mass is. So a
part moving $\Delta$ toward the tail changes it by:

$$
\text{change in static margin} = -\frac{m\,\Delta}{M d}
$$

The flight margin, at the flight's own Mach number, moves by the same amount at any one instant,
since only its center of pressure differs.

### What the equations of motion add

The equations of motion ([Rigid-body flight](flight.md)) are written about the nose tip, $O$, a
point fixed in the airframe, in body axes. $\boldsymbol{\omega}$ is the airframe's rate of turn and $\mathbf{r}$ the center
of mass seen from $O$. The equations already allow for a center of mass that moves through the
airframe and an inertia that changes, because burning propellant does both. Primes there, as
below, mean how fast something changes with time, as seen from the airframe. Then $\mathbf{r}'$ and $\mathbf{r}''$ are the
center of mass's velocity and acceleration through the airframe. $I'$ is how fast the inertia
about $O$ changes. A part that moves adds to those terms, and adds one term more.

Sum Newton's law over every particle of the rocket. Each particle's acceleration is the nose
tip's acceleration, plus the airframe's rotation, plus its own motion inside the airframe. In the
force equation, the particles' motion inside the airframe gives the $\mathbf{r}'$ and $\mathbf{r}''$ terms, with
nothing more. In the moment equation it gives $I'\boldsymbol{\omega}$, and also this term:

$$
\begin{aligned}
&\boldsymbol{\omega} \times \mathbf{h} + \mathbf{h}', \\
&\mathbf{h} = \sum m\,\boldsymbol{\rho} \times \boldsymbol{\rho}'
\end{aligned}
$$

$\mathbf{h}$ is the moving parts' angular momentum about the nose tip, relative to the airframe. $\boldsymbol{\rho}$ is a
part's center and $\boldsymbol{\rho}'$ its velocity inside the airframe. A part only slides, so every point of it
moves at the same $\boldsymbol{\rho}'$. When the part is on the axis, $\boldsymbol{\rho}$ and $\boldsymbol{\rho}'$ both lie along the axis and $\mathbf{h}$
is zero. When it is off the axis, $\mathbf{h}$ is not zero, and the simulator carries it. The sum is over the
parts that move, each with its own $m$, $\boldsymbol{\rho}$ and $\boldsymbol{\rho}'$. On the Rigid-body flight page, $\mathbf{T}_{21}$ is the
name the equations (from RocketPy's documentation) give the sum of the moments about the nose tip.
$\mathbf{T}_{21}$ subtracts $\boldsymbol{\omega} \times \mathbf{h} + \mathbf{h}'$.

The simulator works out how fast the center of mass and the inertia change exactly, from the
cycloid. For a burning motor it still estimates them by differences over a 0.1 ms step. The two add, so a
part can move while the motor burns:

$$
\begin{aligned}
\mathbf{r}' &= \mathbf{r}_a' + \sum m \left(\frac{\boldsymbol{\delta}'}{M} - \frac{\boldsymbol{\delta} M'}{M^2}\right), \\
\mathbf{r}'' &= \mathbf{r}_a'' + \sum m \Bigl(\frac{\boldsymbol{\delta}''}{M} - \frac{2\boldsymbol{\delta}' M'}{M^2} \\
&\qquad + \boldsymbol{\delta}\left(\frac{2M'^2}{M^3} - \frac{M''}{M^2}\right)\Bigr), \\
I' &= I_a' + \sum m \bigl(2(\mathbf{c}\cdot\boldsymbol{\delta}')\,E \\
&\qquad - \boldsymbol{\delta}'\mathbf{c}^{\mathrm{T}} - \mathbf{c}\,{\boldsymbol{\delta}'}^{\mathrm{T}}\bigr)
\end{aligned}
$$

The sums are over the parts that move, each with its own $m$, $\boldsymbol{\delta}$ and $\mathbf{c}$. Here $\mathbf{r}_a$ and $I_a$
are the rocket's with every part where the design puts it. $M'$ and $M''$
are how fast the rocket's mass changes and how fast that changes, both zero once the motor is out. $\boldsymbol{\delta}'$
and $\boldsymbol{\delta}''$ are the part's velocity and acceleration along its move, and $\mathbf{c} = \mathbf{c}_0 + \boldsymbol{\delta}$ is the
part's center now.

## A worked example

The example
[`moving_ballast.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/moving_ballast.rs)
flies the project's 54 mm (2.1 in) test design (`validation/designs/synthetic-54mm-three-fin.json`, a
body 56.3 mm (2.2 in) across) on an [I175](../glossary.md#motor-designation) motor.
The design carries 200 g of ballast in its airframe. The ballast is a cylinder 50 mm (2.0 in) long on the axis, its
center 0.375 m (1.23 ft) aft of the nose tip. At 5 s, well after the 2.5 s burn, it slides 0.3 m (0.98 ft) toward
the tail over one second. What the example prints (the transverse inertia is about an axis across
the rocket through its center of mass, the one it pitches about):

| time (s) | mass (kg) | center of mass (m aft of the nose tip) | transverse inertia (kg·m²) |
|---:|---:|---:|---:|
| 4.00 | 0.8188 | 0.6681 | 0.09556 |
| 5.25 | 0.8188 | 0.6748 | 0.09248 |
| 5.50 | 0.8188 | 0.7048 | 0.08138 |
| 5.75 | 0.8188 | 0.7347 | 0.07483 |
| 7.00 | 0.8188 | 0.7414 | 0.07399 |

By hand, the center of mass moves $0.2 \times 0.3 / 0.8188 = 0.0733\,\mathrm{m}$ aft. At the 5.5 s sample, halfway through
the move, it has gone exactly half of that. The transverse inertia falls because the ballast ends
up near the center of mass. The two-body check gives the change too:

- $\mu = 0.2 \times 0.6188 / 0.8188$ $= 0.1511\,\mathrm{kg}$.
- The rest of the rocket, 0.6188 kg, has its center at

  $$
  \begin{aligned}
  &(0.8188 \times 0.6681 \\
  &\quad - 0.2 \times 0.375) / 0.6188 \\
  &\quad = 0.7628\,\mathrm{m}
  \end{aligned}
  $$

  aft of the tip.
- The ballast's center moves from 0.375 m (1.23 ft) to 0.675 m (2.21 ft). So its distance from the rest's center
  shrinks from 0.3878 m (1.272 ft) to 0.0878 m (0.288 ft).
- The inertia changes by

  $$
  \begin{aligned}
  &0.1511 \times (0.0878^2 - 0.3878^2) \\
  &\quad = -0.0216\,\mathrm{kg\cdot m^2},
  \end{aligned}
  $$

  as the table shows.

The example prints the static margin as `4.297 cal before, 2.996 after, a change of -1.302`, the
change taken from the unrounded values. By hand it is $-0.0733 / 0.0563 = -1.302$, with $d = 0.0563\,\mathrm{m}$.
The apogee barely moves, about 1,730 m (5,680 ft) either way: the example prints
`1729.5 m with the ballast moving, 1729.6 m held still`.

## Checks, limits and sources

How the model is checked, what it leaves out, and its sources.

### How it is checked

The tests are in `hpr_sim::shifts` and `hpr_design::mass`. The last column is what each test
measured, where it records it, and in brackets the bound it holds the code to.

| test | what it shows | measured (bound) |
|---|---|---|
| `a_part_moved_inside_a_body_gives_the_hand_computed_whole` | a point moved inside a cube matches a hand calculation, and the whole rebuilt with the point moved | exact (1e-15) |
| `mass_properties_before_during_and_after_a_shift_match_the_hand_calculation` | the example's rocket before, halfway and after, against the two-body formula | (1e-15 m and kg·m²) |
| `a_moving_mass_shifts_the_static_margin_by_the_hand_calculation` | the static margin at every coast sample of the flight equals $-m\,\Delta\,s(\tau)/(M d)$ from its start | (1e-12 calibers) |
| `a_part_moving_off_the_axis_keeps_both_momenta_in_free_space` | no air or gravity, the rocket turning about all three axes, the ballast mounted 1 cm (0.39 in) off the axis: the angular momentum about the center and the center's velocity stay constant | 7e-12 of the angular momentum (1e-10), 3e-12 m/s (1e-10) |
| `a_shift_s_rates_are_the_derivatives_of_its_mass_properties` | the exact rates against differences of the mass properties, during the burn and after it | $\mathbf{r}'$ 2e-11 m/s (1e-9), $\mathbf{r}''$ 3e-8 of itself (1e-7) |
| `a_fixed_step_follows_a_short_shift_in_its_stops` | the free-flight case with RK4 at 10 ms steps and a 10 ms move: 16 steps across it | 2e-4 m/s (3e-4) |
| `a_canopy_that_opens_while_the_ballast_moves_keeps_the_center_s_velocity` | in a vacuum, a drogue opening halfway through a move keeps the center's velocity, and from then on the center falls freely while the ballast finishes its move | (1e-12 m/s at the opening, 1e-9 m/s after) |
| `a_shift_the_flight_starts_gets_its_stops_too` | a move started at apogee gets its 16 stop times when it starts | exactly 16 steps |
| `a_shift_starts_at_apogee_or_at_its_height_on_the_way_down` | the triggers the flight watches for start the move at the apogee, and at 200 m (656 ft) on the way down | (1e-6 m) |

The free-flight test is the one that checks the new term. Without $\boldsymbol{\omega} \times \mathbf{h} + \mathbf{h}'$, its error would be
the size of the ballast's own angular momentum relative to the airframe. That peaks at 1.8% of
the rocket's angular momentum. It measures under 7e-12.

A first version took the part's rates from differences over a 0.1 ms step, as the motor's are. In free flight it kept the
center's velocity only to 1e-8 m/s, the error of the difference itself, so the rates were made
exact. A check with RK4 taking a 10 ms move in a single step found the center's
velocity off by 0.071 m/s (0.23 ft/s). The 16 stop times across each move bring it under 2e-4.

Every refusal has a test that checks which rule fired, in `shifts_that_cannot_be_made_are_refused`,
`refusals_that_need_a_design_of_their_own` and
`triggers_a_shift_cannot_have_are_refused_in_its_own_words`.

### What it leaves out

- Ballast or a payload that leaves the rocket while the rest flies on is
  [Released mass](released-mass.md), added in
  [the released-mass milestone](../decisions-and-roadmap.md#m1-12b).
- A separation, ejections or a release can't come with shifts. Their pieces and parts are fixed
  before the flight, with every part where the design puts it.
- A part can only slide along the axis, at whatever distance from the axis the design puts it. It
  can't move across the axis or turn.
- The cycloid brings the part to rest smoothly. A real mechanism may stop it with a shock, which a
  rigid airframe can't model.
- The simulator doesn't warn when a shift takes the margin below a safe value. Read the margin
  from the flight's metrics ([Flight metrics](metrics.md#stability-margins)).

The decision record is [ADR-087][adr-087].

### References

- **[MK]** J. L. Meriam and L. G. Kraige, *Engineering Mechanics: Dynamics*. Chapter 4 (kinetics
  of systems of particles) sums the force and moment equations over particles. It also covers angular
  momentum about a moving point. Appendix B has the parallel-axis theorem and the inertia tensor.
- **[N]** R. L. Norton, *Design of Machinery*, the chapter on cam design, with the cycloidal
  displacement

  $$
  s = h\left[\frac{\theta}{\beta} - \frac{1}{2\pi}\sin\frac{2\pi\theta}{\beta}\right].
  $$

- The equations of motion this adds to: the RocketPy technical documentation, "Equations of
  Motion" v0 and v1 ([Rigid-body flight](flight.md)).

[adr-087]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0087-mass-that-moves-along-the-airframe.md
