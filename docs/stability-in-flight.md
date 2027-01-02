# Stability in flight

How far a rocket's center of pressure moves with speed and angle of attack, and which way HPR
Sim's estimate of it can be wrong.

This guide is for a flier who reads a stability margin and wants to know what it means once
the rocket is flying. The margin can come from HPR Sim, another simulator or a hand calculation.
The guide explains where the center of pressure comes from and why speed and the angle of attack
move it. Then it shows how well HPR Sim's follows a wind tunnel's, and which error flatters a
margin. It's one of the guides in *Rocketry explained*, which explain the physics behind the
numbers HPR Sim prints.

> **How far to trust it.** Every number in the text is read by a test from two committed
> files: HPR Sim's center of pressure for the guides' rocket ([report][rocket-report]) and its
> comparison with NASA's wind-tunnel tests of the Arcas Robin rocket
> ([comparison][tunnel]).
>
> That's one shape, in two lengths, at small angles. No hobby rocket's center of pressure
> has been measured. At larger angles HPR Sim is checked against
> [seven models in wind tunnels](physics/aero.md#how-the-curve-compares), mostly reading the
> cautious side.
>
> From just below the speed of sound, HPR Sim's center of pressure read up to 2.42 calibers aft of
> the tunnel's on a longer model. On the one the figure draws, it read up to 1.41 calibers aft.
> Aft flatters a margin.

The guide gives ranges, not verdicts. The safety code and the range safety officer (the RSO)
decide whether a rocket flies.

## Where the air pushes

A rocket's weight acts at its [center of gravity](glossary.md#center-of-gravity-cg) (CG), the
point it balances on. When a gust or a tilted rail turns it, the air meets it at an angle, the
[angle of attack](glossary.md#angle-of-attack). The air then pushes on its side. That push, the
[normal force](glossary.md#normal-force), acts at the
[center of pressure](glossary.md#center-of-pressure-cp) (CP).

If the CP is behind the CG, the push turns the nose back into the oncoming air, as a weathervane
turns. If it's ahead, the push turns the rocket further off, and it tumbles.

The [stability margin](glossary.md#stability-margin) is the distance from the CG back to the CP,
in body diameters, called [calibers](glossary.md#caliber). Each part of the rocket pushes on its
own: the nose near the front, the fins at the back. The CP is the average of the parts' stations,
each weighted by how hard that part pushes per unit of angle, its normal-force slope $C_{N\alpha}$:

$$
\begin{aligned}
x_{\mathrm{CP}} &= \frac{\sum_i C_{N\alpha,i}\, x_i}{\sum_i C_{N\alpha,i}}, \\
\mathrm{margin} &= \frac{x_{\mathrm{CP}} - x_{\mathrm{CG}}}{d}
\end{aligned}
$$

Here $x_{\mathrm{CP}}$ and $x_{\mathrm{CG}}$ are the rocket's center of pressure and center of
gravity. Each part's own center of pressure is $x_i$, and all three are measured back from the nose
tip. The index $i$ runs over the parts, and $d$ is the body's diameter. So anything that makes one
part push harder than the others moves the CP toward that part. So does anything that moves a part's
own center of pressure.

The margin HPR Sim prints as `static margin` is the one this gives at low
speed, with the air straight along the rocket. It's the number
[Barrowman's method](glossary.md#barrowmans-method) gives by hand.
[Check stability for a certification flight](stability-for-certification.md) reads it.

## Speed moves it

Below the speed of sound, air squeezes a little as it flows past, more the faster the rocket
goes. In HPR Sim's model, each fin pushes harder for the same angle as the speed rises. It does so
through the [Prandtl-Glauert](physics/aero.md#fins) factor, the classic correction for that
squeezing. On fins as short as most rockets', the gain is well below the factor itself.

The nose's push, in the [slender-body theory](glossary.md#slender-body-theory) that sets it, doesn't
change with speed. So in the model, as a rocket with fins at its tail speeds up, the fins gain on
the nose and the CP moves aft. In the model the margin grows. The wind tunnel below doesn't bear
this out on the rocket it tested.

Faster than sound, the air can't move aside ahead of a fin. HPR Sim uses
[supersonic linear theory](glossary.md#supersonic-linear-theory) there. At those speeds a fin's
push falls as the speed climbs, while a smooth body's push grows as shocks form along it.

No closed-form method covers the speeds between, so HPR Sim joins its subsonic and supersonic fin
methods with a straight line. In this guide I call that stretch *the join* ([Fins through the speed
of sound][fins-through]). It starts just below the speed of sound. It ends where supersonic theory
starts for the fins, which depends on their shape.

Across the join each fin's own center of pressure also slides aft, from a quarter of the way along
its chord toward the middle. Once supersonic theory takes over, the CP turns and moves forward: the
margin shrinks.

The guides' rocket shows it, as HPR Sim computes it. It's a small rocket for a first certification
flight that the repository keeps for its how-to guides ([its design file][level-1]). No measurement
of this rocket exists.

Straight into the wind, its center of pressure sits 13.99 calibers behind its
nose tip at low speed. By Mach 0.8 it has moved 0.19 calibers aft, and by Mach 1.2, 1.04 calibers
aft. By Mach 3 it sits 1.88 calibers forward of where it started ([report][rocket-report]).
Supersonic linear theory starts for this rocket's fins at Mach 1.37, and the speeds just below that
are in the join. In the join, the tunnel below finds HPR Sim's center of pressure too far aft.

The CG doesn't depend on speed. It moves only as the motor burns, which the flight margin follows.
So each caliber the CP moves is a caliber of margin.

So the margin at zero speed isn't the margin the rocket has at its top speed. `hpr sim` also works out
the flight margin, the small-angle margin at the flight's own Mach number and CG at each moment.
Where its least from the rail to apogee is lower than the static margin's, the readout gives it on
a line of its own, `flight margin`. `--json` always gives it (`min_flight_margin_cal`,
[Flight metrics](physics/metrics.md#stability-margins)). Hold your minimum against the lower of
the two. On a rocket with one fin set behind another each prints as
[a range](cli.md#a-margin-that-prints-as-a-range): take the low ends.

A slow rocket seldom shows that line. A single-stage rocket can, past about twice the speed of sound,
though it is fastest near burnout, when its CG has moved forward too. The worst case is a sustainer
lit at speed. It can pass twice the speed of sound with most of its propellant still aboard, so its
CG is still aft. It can be unstable there while the margin at zero speed reads above one caliber
([Unstable at its own speed](physics/metrics.md#unstable-at-its-own-speed)).

## Against a wind tunnel

NASA tested half-scale models of the Arcas Robin in wind tunnels from Mach 0.6 to 4.63
([comparison][tunnel]). The Arcas Robin is a sounding rocket with a long nose and swept fins.
From Mach 0.6 to 0.8 the tunnel's center of pressure moved forward by 0.69 calibers, while HPR
Sim's moved aft by 0.09 calibers. From there on, the tunnel's took the shape the section above
describes, larger. From Mach 0.8 to 1.2 the tunnel's center of pressure moved aft by 2.60
calibers, then forward by 5.23 calibers by Mach 4.63.

The figure sets HPR Sim's center of pressure against the tunnel's. Its axis doesn't start at the
nose tip.

![A chart of the Arcas Robin's center of pressure against Mach number: the wind tunnel's readings and HPR Sim's line both rise to a peak just past the speed of sound and fall after it; from just below the speed of sound through the shaded join, HPR Sim's sits well aft of the tunnel's, marked as the side that flatters a margin.](images/stability-cp-against-mach.svg)

Each of the tunnel's points was read off the reports' plots to within 0.05 to 0.11 calibers either
way, the band drawn around its dot. At Mach 0.6, HPR Sim's sat 0.22 calibers aft of the tunnel's,
outside that band. At Mach 0.8, still on its subsonic fin method, HPR Sim's sat 1.00
calibers aft of the tunnel's. In the join the tunnel's center of pressure moved aft later and more
steeply than the straight line between Mach 0.8 and 1.2 puts it. HPR Sim's didn't follow it there
either: it sat up to 1.41 calibers aft of the tunnel's, at Mach 0.9.

On the model drawn, HPR Sim's stayed within 0.34 calibers of the tunnel's from Mach 1.2 up. Over
the whole range, 9 of the 12 speeds are within 0.50 calibers, the target the comparison set before measuring. On the
longer model the tunnel also tested, it sat up to 2.42 calibers aft, at Mach 1. At Mach 1.2 it still
sat 0.67 calibers aft. On that model, 5 of its 10 speeds are within the target ([Aerodynamics](physics/aero.md#verification) has the
tables and the slopes).

## Which error flatters

A CP that reads aft of the true one makes the margin read high: the rocket is less stable than the
number says. That's the flattering side for stability, the side to leave extra margin on. A CP
that reads forward costs margin: the rocket is more stable than the number says.

The figure marks the flattering side: the build marks each speed where HPR Sim's error is
positive. The test [`a_cp_aft_of_the_reference_reads_a_higher_margin`][direction-test] pins what
that sign means: a CP aft of the reference's is a positive error. It also pins that HPR Sim's own
margin calculation then reads higher by that much, at any CG. It pins the sign, not how often HPR
Sim errs aft. The marks show that.

At 7 of the 12 speeds HPR Sim's center of pressure sat aft of
the tunnel's. The largest were from just below the speed of sound through the join. So for a
rocket that flies there, read HPR Sim's flight margin as possibly high. The static margin,
taken at zero speed, says nothing about those speeds. These are one rocket's errors, not an upper
limit: a rocket unlike the Arcas Robin may err by more.

## Angle moves it

At an angle of attack the body itself pushes sideways too, as a cylinder does in a side wind.
That push is the [body lift](glossary.md#body-lift). It grows with the square of the angle's sine,
so it's small at small angles and large at large ones. It acts near the middle of the body's
outline seen from the side. On most rockets that point is ahead of the fins, so as the angle grows
the CP moves forward, and the margin shrinks.

At Mach 0.3, the guides' rocket's center of pressure moves forward by 0.13 calibers at 2°, 0.30
calibers at 5°, 0.53 calibers at 10°, and 0.83 calibers at 15° ([report][rocket-report]). Each
shift is from where it sits at the same speed, with the air straight along the rocket.

The printed margins, static and flight, are the small-angle ones, so they don't show this. The
simulated flight does. HPR Sim flies the body lift at each moment's angle. So a rocket leaving the
rail in a crosswind, or knocked by a gust, is turned back toward the wind by a smaller margin than
the printed one.

HPR Sim's body lift has been checked against wind-tunnel tests of bodies without fins
([Body lift](physics/aero.md#body-lift)), and its whole rocket against seven finned models
([How the curve compares](physics/aero.md#how-the-curve-compares)). Averaged over each band of
angles, its center of pressure read ahead of the tunnel's on six of the seven, so the margin at an
angle reads low there, the cautious side. Not every point does. The seventh, the model with the
longest fins, read aft until they stalled. And on the two Arcas Robin models it read a little aft a few degrees
off the path, below the speed of sound. Aft reads a margin high.

## What this guide leaves out

- **The center of gravity's own error.** The margin is only as good as the CG. HPR Sim takes the
  masses from the design file, and its `CG and CP` line says so. Two measurements check it. Balance
  the built rocket loaded, motor in, to check the margin on the pad. Weigh and balance it motor
  out, and enter that as an override; HPR Sim adds the motor's own mass
  ([Check stability for a certification flight](stability-for-certification.md#fly-the-rocket-you-built)).
- **Dynamic stability:** how quickly a disturbed rocket settles, which also depends on its mass,
  its length and the air's damping, and coning or roll. HPR Sim flies these, but this guide covers
  only where the air's push acts.
- **Parts the tunnel comparison doesn't cover.** The margin of a rocket with tube fins, pods or
  freeform fins is checked only against OpenRocket. Compare the margin in both programs
  ([Check stability for a certification flight](stability-for-certification.md#accuracy-of-the-margin)).
- **A rule for how much margin is enough.** That's the safety code's, the RSO's and the published
  guidance's ([Compare with published guidance](stability-for-certification.md#compare-with-published-guidance)),
  not this guide's.

[rocket-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/guide-rocket-cp.json
[tunnel]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/normal-force-vs-mach.json
[level-1]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/guides/level-1.ork
[fins-through]: physics/aero.md#fins-through-mach-1
[direction-test]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/aero_mach.rs
