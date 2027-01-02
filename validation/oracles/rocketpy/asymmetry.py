"""What small build errors do to RocketPy's own example rockets (M1.14f).

No rocket is built perfectly straight. The motor's thrust line sits a little off the axis or leans,
the center of gravity sits a little to one side, and each fin is set at a slightly wrong angle. HPR
Sim takes those errors as inputs to a flight. This script flies RocketPy with the same errors on
its thirteen example rockets, one error at a time, and records how far each one moves the flight.
HPR Sim can then fly the same flights and compare the moves.

It builds on `tip_off.py` and takes from it, unchanged: the pinned RocketPy checkout and the check
that it is the one loaded, each example's rocket, site and rail, the declared constant drag, the
solver's settings, and the state recorded where the lower rail button leaves. Every flight is in
still air with RocketPy's tip-off phase on: after the upper button leaves the rail, the rocket
pivots about the lower one until that leaves too.

**Axes.** RocketPy's body axes are HPR Sim's (`docs/physics/frames.md`): z runs along the rocket's
axis toward the nose, and x and y lie across it. "Toward x" below means that body x. Each case
records which way the three axes point at the start (`body_axes_at_start`), east, north and up.

**The flights**, for each rocket:

- `symmetric`: nothing off the axis.
- `thrust_offset`: the thrust line moved 1 mm toward x, still parallel to the axis
  (`Rocket.add_thrust_eccentricity`). RocketPy adds the moment `r x F` of that offset.
- `cg_offset`: the center of gravity moved 1 mm toward x (`Rocket.add_cm_eccentricity`). RocketPy
  does it by moving the lines of the thrust and of the air's forces 1 mm toward -x, about a center
  of gravity it still calls the origin. The whole center of gravity is off by the same 1 mm all
  flight, wet and dry, and the inertia is not changed. The surfaces' own positions and the rail
  buttons stay where they were. The call comes last, after every surface is added: a surface added
  after it would be shifted a second time (`Rocket.__evaluate_single_surface_cp_to_cdm`).
- `thrust_tilt`: the thrust turned 0.1 deg toward x about the nozzle exit. RocketPy has no such
  input, so `TiltedThrust` writes it into its equations; see below.
- `individual_fins`: the fin set replaced by its fins one by one (`rocketpy.TrapezoidalFin`), all
  straight. It should fly as `symmetric` does. How far it doesn't is recorded, and the next two are
  measured from it.
- `fin_trim`: fin k, at the angle `theta_k`, canted by `0.25 deg * cos(theta_k - psi)`, with `psi`
  fin 0's angle. The cants sum to zero, so they don't turn the rocket about its axis at zero angle
  of attack. What is left is a push to one side at the fins.
- `one_fin`: fin 0 alone canted 0.25 deg. It pushes to one side and spins the rocket too.
- `one_fin_span_damped`: `one_fin` again, with its spin damped along the fins' span; see below. It is
  there to say why another program's `one_fin` may part from RocketPy's.

**The tilted thrust.** `TILT_SUBSTITUTIONS` are two edits to the source of
`Flight.u_dot_generalized`, made the way `corrections.py` makes its own: each must match exactly
once, or the script stops. With `T` the thrust and `d` the tilt, the force becomes
`T (sin d, 0, cos d)`, and its moment about the center of dry mass, `r_nozzle x F`, is added to the
others. RocketPy's equations are written about the center of dry mass and move the moment to the
center of gravity themselves.

The tip-off phase needs no edit. `Flight.udot_rail2` builds no force of its own except the
button's: it calls `u_dot_generalized` for the free rocket's accelerations and then corrects them
for the button. So the tilted thrust reaches it through that call, and adding it there too would
count it twice. The script stops if that stops being so (`tip_off_phase_follows`). While both
buttons are on the rail (`Flight.udot_rail1`) the rocket is guided, and only the thrust along the
rail counts. That is left at `T`, where the tilt would make it `T cos d`: 1.5 parts in a million
less.

**What a positive cant does.** `fin_record` measures it from RocketPy's own force on fin 0 at zero
angle of attack, and stops unless every Mach number agrees: a positive cant pushes the fin toward
the side of decreasing `theta`, clockwise as seen from ahead of the nose. That is HPR Sim's sign
too. It is the sign of RocketPy's individual fins only. RocketPy's symmetric fin set turns the
rocket the other way for a positive cant (`Fins.compute_forces_and_moments`), and no flight here
cants one.

**How a spin is damped.** A spinning fin's tip meets the air faster than its root. Barrowman adds that up
along the span (1967, eq. 3-40 to 3-48): with `a` the fin's force slope per unit of its own area, `c`
its chord and `r` the distance from the axis, a spin `p` at the speed `V` is damped by
`(1/2) rho V a p` times the integral of `c r^2` along the span, and by an interference factor. HPR Sim
does the same. RocketPy's separate fins don't, for a reason its code gives: the air a spin moves past
each fin is already in the air its force is taken from (`Fin.compute_forces_and_moments`), so a damping
term beside it would count it twice. That differs in two ways. The air is taken at the fin's one center
of pressure, which amounts to the center's `r^2` over the whole fin: 6% to 10% less on the rockets here.
And the roll takes the body's factor for a cant's push, not the larger one for a spin: 18% to 27% less.
The two together are recorded for each rocket (`roll_damping_over_barrowmans`). So a rocket with one fin
off spins faster in `one_fin` than Barrowman's damping lets it, and its push to one side is spread
round sooner. `SpanDampedFin` flies the same fins with Barrowman's integral and factor.

RocketPy's symmetric fin set does take the integral (`Fins.evaluate_roll_parameters`), but it divides
it by the rocket's reference area where `a` needs the fin's own, since its fin slope is already on the
reference area. That is off by the fin's area over the reference area, 0.57 to 2.68 on the rockets here,
so it is not what `SpanDampedFin` uses.

**Fin angles.** HPR Sim puts fin k at `theta_0 + 2 pi k / N` from +x toward +y. RocketPy's
`angular_position` is 90 deg less, since its zero is +y. `fin_record` doesn't assume that: it works
each fin's angle out from RocketPy's rotation matrix and from the fin's center of pressure in the
body, and checks both against the committed design, `validation/designs/rocketpy-<name>.json`.

**Where RocketPy measures speed.** RocketPy's position and velocity are those of the center of dry
mass. HPR Sim's are the center of gravity's. They differ while propellant is left and the rocket is
turning, so the angle of attack is recorded at both points. At burnout they are the same point.

**Tail first.** RocketPy's separate fins are not fit to fall backward. Each takes its angle of
attack from an `arctan2` (`Fin.compute_forces_and_moments`), which jumps from +180 to -180 deg as
the air behind the rocket crosses the fin's plane, and its force jumps with it. Two rockets fall
tail-first for the whole of their apogee parachute's 1 s lag, and RocketPy's integration stalls
there: NDRT 2020, whose whole fin set stalls too, so `tip_off.py` already flies it with no lag, and
Bella Lui, where one separate fin flips at every step (`NO_LAG_FOR_FINS`). Both open that parachute
at apogee with no lag, in all of their flights, and the output says so (`declared`). It moves no
apogee, only the landing point. The other rockets' flights end. Where one swings past 90 deg after
apogee its separate fins and its fin set do not push alike, and `individual_fins` shows how little
that moves the landing point.

**The checks.** Every run makes them before it writes anything, and `--check-equations` makes them
alone and prints one line:

- With the thrust tilted, during the burn, at no airspeed and no turning, the free rocket's angular
  acceleration is the thrust's moment about the center of gravity over the inertia there, and the
  center of gravity accelerates sideways as force over mass says.
- On the lower button, the same rocket turns about the button as a pendulum does, and the button
  doesn't move across the rail.
- With a tilt of zero, the edited equations fly the symmetric flight again bit for bit.

`--check` makes them on `CHECKED` alone, flies every flight of those rockets and compares each number
with the committed file, writing nothing. The gate runs it, so a file edited by hand, or left behind
by a change here, is found.

Run from the repository root with the oracle environment:

    refs/venv/bin/python validation/oracles/rocketpy/asymmetry.py \\
        > validation/fixtures/flight/rocketpy-asymmetries.json
    refs/venv/bin/python validation/oracles/rocketpy/asymmetry.py --check-equations
    refs/venv/bin/python validation/oracles/rocketpy/asymmetry.py --check

Case names after the script's name fly only those rockets. RocketPy is MIT-licensed
(`THIRD-PARTY-NOTICES.md`).
"""

import hashlib
import importlib.metadata
import inspect
import json
import math
import os
import platform
import sys
import threading
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

# `tip_off` first: it puts the pinned checkout ahead of the installed release.
import tip_off  # noqa: E402

import numpy as np  # noqa: E402
from rocketpy import Flight, NoseCone, TrapezoidalFin, TrapezoidalFins  # noqa: E402
from rocketpy.mathutils.vector_matrix import Matrix, Vector  # noqa: E402

import corrections  # noqa: E402
import flight  # noqa: E402
import recovery  # noqa: E402

COMMAND = "refs/venv/bin/python validation/oracles/rocketpy/asymmetry.py"
CHECK_FLAG = "--check-equations"
COMPARE_FLAG = "--check"
FIXTURE = Path("validation/fixtures/flight/rocketpy-asymmetries.json")
# The rockets `--check` flies: one off a tilted rail, and one whose parachute opens with no lag.
CHECKED = ("valetudo", "bella-lui")
# How far a number may move on another machine's floating point: this share of itself, or this much.
SAME_FRACTION, SAME = 1e-6, 1e-6

# The sizes flown: about what a careful builder's rocket still has, and small enough that a move
# is close to proportional to its cause.
THRUST_OFFSET_M = 0.001
CG_OFFSET_M = 0.001
THRUST_TILT_DEG = 0.1
FIN_CANT_DEG = 0.25

# Each flight, and the one its move is measured from.
MEASURED_FROM = {
    "thrust_offset": "symmetric",
    "cg_offset": "symmetric",
    "thrust_tilt": "symmetric",
    "individual_fins": "symmetric",
    "fin_trim": "individual_fins",
    "one_fin": "individual_fins",
    "one_fin_span_damped": "individual_fins",
}

# The angle of attack is read this often over the first second after the lower button leaves.
ANGLE_WINDOW_S = 1.0
ANGLE_STEP_S = 0.001

# One fin's force and center of pressure are recorded every 0.1 in Mach, to the top of the
# declared drag table.
FIN_MACH_STEP = 0.1
FIN_MACH_TOP = 3.0

# The rocket, besides `tip_off.no_lag`'s, whose flights open the apogee parachute with no lag: with
# its fins one by one its fall through the lag stalls the integration (the module says how).
FINS_STALL_IN_THE_LAG = ("bella-lui",)
NO_LAG_FOR_FINS = (
    "the parachute that opens at apogee opens with no lag, in every flight of this rocket: with "
    "the fins one by one, RocketPy's integration of the tail-first fall through the lag had not "
    f"finished after {tip_off.WATCHDOG_S} s of wall time"
)

# The edits that tilt the thrust in `Flight.u_dot_generalized`, as (RocketPy's, tilted). The first
# adds the thrust's moment about the center of dry mass, beside RocketPy's own moments for an
# offset thrust; the second replaces the force.
TILT_SUBSTITUTIONS = [
    (
        "        M3 += self.rocket.cp_eccentricity_x * R2 - self.rocket.cp_eccentricity_y * R1\n",
        "        M3 += self.rocket.cp_eccentricity_x * R2 - self.rocket.cp_eccentricity_y * R1\n"
        "        thrust = Vector(\n"
        "            [\n"
        "                net_thrust * np.sin(self.thrust_tilt_rad),\n"
        "                0,\n"
        "                net_thrust * np.cos(self.thrust_tilt_rad),\n"
        "            ]\n"
        "        )\n"
        "        thrust_moment = r_NOZ ^ thrust\n"
        "        M1 += thrust_moment.x\n"
        "        M2 += thrust_moment.y\n"
        "        M3 += thrust_moment.z\n",
    ),
    (
        "            Vector([0, 0, net_thrust])\n",
        "            thrust\n",
    ),
]

# The one line by which the tip-off phase takes its forces and moments.
TIP_OFF_TAKES_FREE = "self.u_dot_generalized(t, u, post_processing=post_processing)"

# How closely the equations must match the hand calculation: as a share of the angular
# acceleration, and in m/s^2.
ANGULAR_TOLERANCE = 1e-9
ACCELERATION_TOLERANCE_M_S2 = 1e-9


def fail(message):
    sys.exit(f"asymmetry.py: {message}")


def finite(value, label):
    return flight.finite(value, label)


def tilted_source():
    """`Flight.u_dot_generalized`'s source with the thrust tilted, each edit made exactly once."""
    source = inspect.getsource(Flight.u_dot_generalized)
    for released, tilted in TILT_SUBSTITUTIONS:
        found = source.count(released)
        if found != 1:
            fail(f"RocketPy's u_dot_generalized holds {found} copies of {released!r}, not one; it "
                 "has changed, so the tilted thrust no longer applies as written")
        source = source.replace(released, tilted)
    return source


def tip_off_phase_follows():
    """Stops the script unless the tip-off phase takes every force but the button's from
    `u_dot_generalized`: it calls it once and never names the thrust or an eccentricity."""
    source = inspect.getsource(Flight.udot_rail2)
    if source.count(TIP_OFF_TAKES_FREE) != 1 or "thrust" in source or "eccentricity" in source:
        fail("RocketPy's udot_rail2 no longer takes the thrust from u_dot_generalized alone, so "
             "the tilted thrust no longer reaches the tip-off phase as written")


class TiltedThrust(Flight):
    """RocketPy's flight with its thrust turned by `thrust_tilt_rad` toward body x about the
    nozzle exit. `Flight.__init__` flies at once, so the tilt is a class attribute: see
    `tilted_by`."""

    thrust_tilt_rad = 0.0
    u_dot_generalized = corrections.compiled(
        tilted_source(), "<u_dot_generalized with the thrust tilted>"
    )


def tilted_by(degrees):
    """The flight class with this much tilt."""
    return type("TiltedThrust", (TiltedThrust,), {"thrust_tilt_rad": math.radians(degrees)})


def declared_recovery(name, rail):
    """Why this rocket's flights open the apogee parachute with no lag, or None where they keep the
    example's own."""
    if tip_off.no_lag(rail, "still"):
        return tip_off.NO_LAG
    return NO_LAG_FOR_FINS if name in FINS_STALL_IN_THE_LAG else None


def without_lag(inputs, rail):
    """The example's inputs, with the parachute that opens at apogee opening with no lag where
    `declared_recovery` says so."""
    if declared_recovery(inputs["name"], rail) is None:
        return inputs
    geometry = dict(inputs["geometry"])
    geometry["parachutes"] = [
        {**chute, "lag": 0.0} if chute["trigger"]["kind"] == "apogee" else chute
        for chute in geometry["parachutes"]
    ]
    return {**inputs, "geometry": geometry}


def fin_set_of(rocket, name):
    """The rocket's one fin set and its position."""
    sets = [
        (surface, position)
        for surface, position in rocket.aerodynamic_surfaces
        if isinstance(surface, TrapezoidalFins)
    ]
    if len(sets) != 1:
        fail(f"{name} has {len(sets)} trapezoidal fin sets, not one")
    fins, position = sets[0]
    if fins.cant_angle != 0:
        fail(f"{name}'s fin set is canted already")
    return fins, position


def design_fin_angles(name, fins):
    """Each fin's angle from +x toward +y, rad, as HPR Sim places them for the committed design:
    the set's base angle and equal steps from it. Checks the design's fins are the ones flown."""
    path = Path(f"validation/designs/rocketpy-{name}.json")
    found = []

    def walk(node):
        if isinstance(node, dict):
            if isinstance(node.get("fin_set"), dict):
                found.append(node["fin_set"])
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    walk(json.loads(path.read_text()))
    if len(found) != 1:
        fail(f"{path} has {len(found)} fin sets, not one")
    design = found[0]
    planform = design["planform"]
    pairs = [
        (design["count"], fins.n),
        (planform["root_chord_m"], fins.root_chord),
        (planform["tip_chord_m"], fins.tip_chord),
        (planform["span_m"], fins.span),
        (planform["sweep_m"], fins.sweep_length),
        (design["cant_rad"], 0.0),
    ]
    if any(abs(ours - theirs) > 1e-12 for ours, theirs in pairs):
        fail(f"{path}'s fins are not the ones RocketPy flies: {pairs}")
    return [design["base_angle_rad"] + 2 * math.pi * k / fins.n for k in range(fins.n)]


def cants_of(kind, angles):
    """Each fin's cant in a flight, deg, in RocketPy's sign."""
    if kind == "individual_fins":
        return [0.0 for _ in angles]
    if kind == "fin_trim":
        return [FIN_CANT_DEG * math.cos(angle - angles[0]) for angle in angles]
    return [FIN_CANT_DEG if k == 0 else 0.0 for k in range(len(angles))]


class SpanDampedFin(TrapezoidalFin):
    """A separate fin whose spin is damped along its span, by Barrowman's integral, and not at its one
    center of pressure."""

    def compute_forces_and_moments(
        self, stream_velocity, stream_speed, stream_mach, rho, cp, omega, *args
    ):
        *others, _ = super().compute_forces_and_moments(
            stream_velocity, stream_speed, stream_mach, rho, cp, omega, *args
        )
        # The roll it would have with the air the spin moves past it taken away.
        steady = stream_velocity + (Vector([0, 0, omega[2]]) ^ cp)
        *_, roll = super().compute_forces_and_moments(
            steady, abs(steady), stream_mach, rho, cp, omega, *args
        )
        slope_per_area = (
            self.clalpha_single_fin.get_value_opt(stream_mach) * self.reference_area / self.Af
        )
        damping = (
            0.5 * rho * stream_speed * slope_per_area * omega[2]
            * self.roll_damping_interference_factor * second_moment(self)
        )
        return (*others, roll - damping)


def second_moment(fin):
    """The integral along the span of the chord times the distance from the axis squared, m^4. By
    three-point Gauss quadrature, which is exact for its cubic."""
    points, weights = np.polynomial.legendre.leggauss(3)
    along = 0.5 * fin.span * (points + 1)
    chord = fin.root_chord + (fin.tip_chord - fin.root_chord) * along / fin.span
    return float(0.5 * fin.span * np.sum(weights * chord * (fin.rocket_radius + along) ** 2))


def split_fins(rocket, name, cants, span_damped=False):
    """Replaces the rocket's fin set by its fins one by one, each with its cant, damped along the span
    where `span_damped`. Returns them."""
    fins, position = fin_set_of(rocket, name)
    angles = design_fin_angles(name, fins)
    rocket.aerodynamic_surfaces.remove(fins)
    del rocket.surfaces_cp_to_cdm[fins]
    split = []
    one = SpanDampedFin if span_damped else TrapezoidalFin
    for k, (angle, cant) in enumerate(zip(angles, cants)):
        fin = one(
            # RocketPy measures the angle from +y (`Fin._compute_leading_edge_position`).
            angular_position=math.degrees(angle) - 90,
            root_chord=fins.root_chord,
            tip_chord=fins.tip_chord,
            span=fins.span,
            rocket_radius=fins.rocket_radius,
            cant_angle=cant,
            sweep_length=fins.sweep_length,
            airfoil=fins.airfoil,
            name=f"Fin {k}",
        )
        rocket.add_surfaces(fin, position.z)
        split.append(fin)
    return split


def damping_over_barrowmans(name, rocket, split):
    """The roll moment that damps a slow spin of the separate fins `split`, at no angle of attack,
    over Barrowman's integral for them. Stops if it is not the same at every Mach number."""
    speed, density, spin = 100.0, 1.0, Vector([0, 0, 1e-3])
    ratios = []
    for mach in (0.0, 0.5, 1.0, 2.0, 3.0):
        moments = {}
        for turning in (spin, Vector([0, 0, 0])):
            moments[turning is spin] = sum(
                fin.compute_forces_and_moments(
                    Vector([0, 0, -speed]) - (turning ^ cp),
                    abs(Vector([0, 0, -speed]) - (turning ^ cp)),
                    mach, density, cp, turning,
                )[5]
                for fin, cp in ((fin, rocket.surfaces_cp_to_cdm[fin]) for fin in split)
            )
        # The canted fin turns the rocket whether it spins or not: the difference is the damping.
        damping = moments[False] - moments[True]
        barrowman = sum(
            0.5 * density * speed * spin[2]
            * fin.clalpha_single_fin.get_value_opt(mach) * fin.reference_area / fin.Af
            * fin.roll_damping_interference_factor * second_moment(fin)
            for fin in split
        )
        ratios.append(damping / barrowman)
    if max(ratios) - min(ratios) > 1e-6:
        fail(f"{name}: the fins' damping over Barrowman's is not one number: {ratios}")
    return finite(sum(ratios) / len(ratios), "damping over Barrowman's")


def fin_record(name, rocket, split, fins, tip):
    """What HPR Sim needs to fly the same canted fins, read from RocketPy's: each fin's angle, and
    one fin's force and center of pressure against Mach number. `rocket` carries the fins one by
    one with fin 0 alone canted; `fins` is the set they replace and `tip` the nose tip's height
    above the center of dry mass, m. Stops if a fin is not at the design's angle, if fin 0 is not
    pushed the way the module says, or if the fins do not add up to the set."""
    angles = design_fin_angles(name, fins)
    for angle, fin in zip(angles, split):
        # The fin's span direction, and its center of pressure, in the body.
        span = fin._rotation_fin_to_body @ Vector([0, 1, 0])
        cp = rocket.surfaces_cp_to_cdm[fin]
        for what, x, y in (("span", span.x, span.y), ("center of pressure", cp.x, cp.y)):
            # A canted fin turns about its root chord's middle, not its center of pressure, which
            # so moves a little sideways: allow it that.
            slack = 1e-12 + abs(fin.root_chord * fin.cant_angle_rad / math.hypot(x, y))
            off = math.remainder(math.atan2(y, x) - angle, 2 * math.pi)
            if abs(off) > (1e-12 if what == "span" else slack):
                fail(f"{name}: RocketPy's {fin.name} has its {what} {off} rad from the design's "
                     "angle")
    canted, straight = split[0], split[1]
    # Toward increasing angle at fin 0, across its span.
    around = Vector([-math.sin(angles[0]), math.cos(angles[0]), 0])
    speed, density = 100.0, 1.0
    pressure_area = 0.5 * density * speed**2 * rocket.area
    machs = [
        round(index * FIN_MACH_STEP, 10) for index in range(round(FIN_MACH_TOP / FIN_MACH_STEP) + 1)
    ]
    cp = rocket.surfaces_cp_to_cdm[straight]
    radius = math.hypot(cp.x, cp.y)
    roll_factor = canted.roll_forcing_interference_factor / canted.lift_interference_factor
    slopes, stations = [], []
    for mach in machs:
        slope = canted.clalpha.get_value_opt(mach) * canted.reference_area / rocket.area
        *force, _, _, roll = canted.compute_forces_and_moments(
            Vector([0, 0, -speed]), speed, mach, density, rocket.surfaces_cp_to_cdm[canted],
            Vector([0, 0, 0]),
        )
        force = Vector(force)
        cant = canted.cant_angle_rad
        # A push toward decreasing angle, along the turned fin's own normal, so a cosine across
        # the body and a sine toward the tail.
        push = -slope * cant * math.cos(cant)
        expected = (push, -slope * cant * math.sin(cant), push * radius * roll_factor)
        measured = tuple(part / pressure_area for part in (force @ around, force.z, roll))
        if any(abs(a - b) > 1e-12 * slope for a, b in zip(expected, measured)):
            fail(f"{name}, Mach {mach}: RocketPy's canted fin gives {measured}, not {expected}")
        whole = fins.clalpha_multiple_fins.get_value_opt(mach) * fins.reference_area / rocket.area
        if abs(whole - slope * fins.n / 2) > 1e-12 * whole:
            fail(f"{name}, Mach {mach}: {fins.n} fins of slope {slope} do not add up to the set's "
                 f"{whole}")
        slopes.append(finite(slope, "one fin's force slope"))
        # RocketPy's fin has one center of pressure at every Mach number. The straight fin's is
        # the one recorded: the canted fin's moves with the cant.
        stations.append(finite(tip - cp.z, "center of pressure"))
    return {
        "count": fins.n,
        "angle_rad": [finite(angle, "fin angle") for angle in angles],
        "rocketpy_angular_position_deg": [
            finite(fin.angular_position, "angular position") for fin in split
        ],
        "cant_deg": {
            kind: [finite(cant, "cant") for cant in cants_of(kind, angles)]
            for kind in ("individual_fins", "fin_trim", "one_fin")
        },
        "mach": machs,
        "force_slope_per_rad": slopes,
        "cp_station_m": stations,
        "cp_radius_m": finite(radius, "center of pressure's radius"),
        "roll_moment_factor": finite(roll_factor, "roll moment factor"),
        "roll_damping_over_barrowmans": damping_over_barrowmans(name, rocket, split),
    }


def fly(inputs, site, rail, kind, tilt_deg=None):
    """One flight of this kind. Returns RocketPy's flight, its rocket and, where the fins are flown
    one by one, the fins. `tilt_deg` flies the edited equations with that tilt."""
    name = inputs["name"]
    label = f"{name}, {kind}"
    rocket = tip_off.build_rocket(dict(inputs))
    split = None
    if kind == "thrust_offset":
        rocket.add_thrust_eccentricity(x=THRUST_OFFSET_M, y=0)
    elif kind == "cg_offset":
        rocket.add_cm_eccentricity(x=CG_OFFSET_M, y=0)
    elif kind in ("individual_fins", "fin_trim", "one_fin", "one_fin_span_damped"):
        fins, _ = fin_set_of(rocket, name)
        cants = cants_of(kind, design_fin_angles(name, fins))
        split = split_fins(rocket, name, cants, kind == "one_fin_span_damped")
    env = recovery.environment_of({**site, "wind_u": 0.0, "wind_v": 0.0})

    def stop():
        print(f"asymmetry.py: {label}: the flight had not ended after {tip_off.WATCHDOG_S} s of "
              "wall time", file=sys.stderr, flush=True)
        os._exit(1)

    watchdog = threading.Timer(tip_off.WATCHDOG_S, stop)
    watchdog.daemon = True
    watchdog.start()
    flown = (Flight if tilt_deg is None else tilted_by(tilt_deg))(
        rocket=rocket,
        environment=env,
        rail_length=rail["rail_length_m"],
        inclination=rail["inclination_deg"],
        heading=rail["heading_deg"],
        **flight.SOLVER,
    )
    watchdog.cancel()
    if flown.t_final >= flight.SOLVER["max_time"]:
        fail(f"{label}: the flight did not end before the time cap")
    if flown.apogee <= site["elevation"]:
        fail(f"{label}: apogee {flown.apogee} is not above the site")
    if not flown.tip_off_duration > 0:
        fail(f"{label}: the tip-off phase did not run")
    if not flown.tip_off_end_time + ANGLE_WINDOW_S < flown.apogee_time:
        fail(f"{label}: apogee comes within {ANGLE_WINDOW_S} s of the rail")
    if not flown.tip_off_end_time < rocket.motor.burn_out_time < flown.apogee_time:
        fail(f"{label}: the motor does not burn out between the rail and apogee")
    return flown, rocket, split


def body_axes(flown, t):
    """The body's x, y and z axes at `t`, each as east, north and up."""
    rotation = Matrix.transformation(
        [getattr(flown, name).get_value_opt(t) for name in ("e0", "e1", "e2", "e3")]
    )
    columns = [rotation @ Vector(unit) for unit in ([1, 0, 0], [0, 1, 0], [0, 0, 1])]
    return [[finite(part, "body axis") for part in column] for column in columns]


def velocity_at(flown, t):
    """The velocity of the center of dry mass at `t`: east, north and up, m/s."""
    return [
        finite(getattr(flown, name).get_value_opt(t), "velocity") for name in ("vx", "vy", "vz")
    ]


def rates_at(flown, t):
    """The body rates about x, y and z at `t`, rad/s."""
    return [
        finite(getattr(flown, name).get_value_opt(t), "body rate") for name in ("w1", "w2", "w3")
    ]


def angle_between(a, b):
    """The angle between two vectors, deg, accurate for a small one."""
    a, b = np.array(a), np.array(b)
    return math.degrees(math.atan2(np.linalg.norm(np.cross(a, b)), np.dot(a, b)))


def angles_of_attack(flown, rocket, t):
    """The angle between the nose's direction and the rocket's velocity in still air, deg: at the
    center of dry mass, and at the point of the body where the center of gravity is."""
    axes = np.array(body_axes(flown, t))
    velocity = np.array(velocity_at(flown, t))
    lever = np.array([0.0, 0.0, -rocket.com_to_cdm_function.get_value_opt(t)])
    at_cg = velocity + axes.T @ np.cross(rates_at(flown, t), lever)
    return angle_between(axes[2], velocity), angle_between(axes[2], at_cg)


def after_the_rail(flown, rocket):
    """The angle of attack over the first second after the lower button leaves."""
    start = flown.tip_off_end_time
    steps = round(ANGLE_WINDOW_S / ANGLE_STEP_S)
    rows = [angles_of_attack(flown, rocket, start + ANGLE_STEP_S * i) for i in range(steps + 1)]
    record = {}
    for column, point in enumerate(("center_of_dry_mass", "center_of_gravity")):
        series = [finite(row[column], "angle of attack") for row in rows]
        largest = max(range(len(series)), key=series.__getitem__)
        record[f"at_{point}"] = {
            "largest_deg": series[largest],
            "largest_after_s": ANGLE_STEP_S * largest,
            "after_half_a_second_deg": series[steps // 2],
            "after_one_second_deg": series[steps],
        }
    return record


def record_of(flown, rocket, site, rail):
    """What is recorded of one flight."""
    burnout = finite(rocket.motor.burn_out_time, "burnout time")
    return {
        "apogee_agl_m": finite(flown.apogee - site["elevation"], "apogee"),
        "apogee_time_s": finite(flown.apogee_time, "time to apogee"),
        "apogee_east_m": finite(flown.apogee_x, "apogee east"),
        "apogee_north_m": finite(flown.apogee_y, "apogee north"),
        "landing_east_m": finite(flown.x_impact, "landing east"),
        "landing_north_m": finite(flown.y_impact, "landing north"),
        "flight_time_s": finite(flown.t_final, "flight time"),
        "upper_button_leaves_s": finite(flown.out_of_rail_time, "rail-exit time"),
        "lower_button_leaves": tip_off.state_at(flown, flown.tip_off_end_time, rail),
        "burnout": {
            "time_s": burnout,
            "velocity_m_s": velocity_at(flown, burnout),
            "axis": body_axes(flown, burnout)[2],
            "body_rates_rad_s": rates_at(flown, burnout),
        },
        "angle_of_attack": after_the_rail(flown, rocket),
    }


def moved(base, other):
    """What an error moved: the flight with it less `base`."""
    result = {
        "apogee_m": other["apogee_agl_m"] - base["apogee_agl_m"],
        "apogee_percent": 100 * (other["apogee_agl_m"] / base["apogee_agl_m"] - 1),
    }
    for point in ("apogee", "landing"):
        east, north = (
            other[f"{point}_{way}_m"] - base[f"{point}_{way}_m"] for way in ("east", "north")
        )
        result[f"{point}_point_east_m"] = east
        result[f"{point}_point_north_m"] = north
        result[f"{point}_point_percent_of_apogee"] = (
            100 * math.hypot(east, north) / base["apogee_agl_m"]
        )
    before, after = (
        np.array(one["burnout"]["velocity_m_s"]) for one in (base, other)
    )
    turn = after / np.linalg.norm(after) - before / np.linalg.norm(before)
    result["burnout_direction_east"] = float(turn[0])
    result["burnout_direction_north"] = float(turn[1])
    result["burnout_turn_deg"] = angle_between(before, after)
    return {key: finite(value, f"moved {key}") for key, value in result.items()}


def check_tilted_thrust(name, site, symmetric, level, tilted):
    """The module's three checks on one rocket: `symmetric` as RocketPy flies it, `level` on the
    edited equations with no tilt, and `tilted` with it. Returns the largest misses of the angular
    acceleration (as a share of it) and of the acceleration, m/s^2."""
    before, after = (np.array(one.solution, dtype=float) for one in (symmetric, level))
    if before.shape != after.shape or before.tobytes() != after.tobytes():
        fail(f"{name}: the edited equations with no tilt do not fly the symmetric flight again")
    rocket = tilted.rocket
    motor = rocket.motor
    tilt = math.radians(THRUST_TILT_DEG)
    height = site["elevation"] + 100.0
    dry, sign = rocket.center_of_dry_mass_position, rocket._csys
    nozzle = (rocket.nozzle_position - dry) * sign
    button = (rocket.rail_buttons[0].position.z - dry) * sign
    upright = list(tilted.solution[0][7:11])
    leaning = [0.9, 0.1, -0.2, 0.3]
    leaning = [part / math.sqrt(sum(p * p for p in leaning)) for part in leaning]
    worst_angular = worst_acceleration = 0.0
    for share in (0.1, 0.35, 0.6, 0.85):
        t = share * motor.burn_out_time
        mass = rocket.total_mass.get_value_opt(t)
        # The center of gravity from RocketPy's own position of it, not from the vector its
        # equations use.
        center = (rocket.center_of_mass.get_value_opt(t) - dry) * sign
        thrust = motor.thrust.get_value_opt(t) + motor.pressure_thrust(
            tilted.env.pressure.get_value_opt(height)
        )
        if not thrust > 0:
            fail(f"{name}: no thrust at {t} s to check the tilt on")
        across = thrust * math.sin(tilt)
        about_dry = rocket.get_inertia_tensor_at_time(t)
        inertia = np.array([[about_dry[i][j] for j in range(3)] for i in range(3)])
        inertia -= mass * center**2 * np.diag([1.0, 1.0, 0.0])
        gravity = tilted.env.gravity.get_value_opt(height)
        for attitude, on_button in ((leaning, False), (upright, True)):
            state = [0.0, 0.0, height, 0.0, 0.0, 0.0, *attitude, 0.0, 0.0, 0.0]
            rate = (tilted.udot_rail2 if on_button else tilted.u_dot_generalized)(t, state)
            rotation = Matrix.transformation(attitude)
            to_body = np.array([[rotation[i][j] for j in range(3)] for i in range(3)]).T
            weight = to_body @ np.array([0.0, 0.0, -mass * gravity])
            acceleration = to_body @ np.array([float(part) for part in rate[3:6]])
            angular = np.array([float(part) for part in rate[10:13]])
            if on_button:
                # About the button, with the thrust at the nozzle and the weight at the center of
                # gravity; the button takes the rest and does not move across the rail.
                arm = center - button
                moment = np.array([
                    -arm * weight[1], (nozzle - button) * across + arm * weight[0], 0.0
                ])
                about = inertia + mass * arm**2 * np.diag([1.0, 1.0, 0.0])
                expected = np.linalg.solve(about, moment)
                miss = acceleration + np.cross(angular, [0.0, 0.0, button])
            else:
                # About the center of gravity, which moves as force over mass says.
                moment = np.array([0.0, (nozzle - center) * across, 0.0])
                expected = np.linalg.solve(inertia, moment)
                miss = acceleration + np.cross(angular, [0.0, 0.0, center]) - (
                    np.array([across, 0.0, 0.0]) + weight
                ) / mass
            worst_angular = max(
                worst_angular, np.linalg.norm(angular - expected) / np.linalg.norm(expected)
            )
            # Across the body only: along it the equations carry the propellant's own motion too.
            worst_acceleration = max(worst_acceleration, float(np.hypot(miss[0], miss[1])))
    if worst_angular > ANGULAR_TOLERANCE or worst_acceleration > ACCELERATION_TOLERANCE_M_S2:
        fail(f"{name}: with the thrust tilted RocketPy's equations miss the hand calculation by "
             f"{worst_angular} of the angular acceleration and {worst_acceleration} m/s^2")
    return float(worst_angular), worst_acceleration


def fly_case(document, name):
    """Every flight of one rocket, its checks, and what is recorded of it."""
    inputs = recovery.mass_case(document, name)
    inputs["name"] = name
    site, rail = tip_off.site_and_rail(name, document)
    inputs = without_lag(inputs, rail)
    flights, carried, fins = {}, None, None
    flown_symmetric = None
    for kind in ("symmetric", *MEASURED_FROM):
        tilt = THRUST_TILT_DEG if kind == "thrust_tilt" else None
        flown, rocket, split = fly(inputs, site, rail, kind, tilt)
        flights[kind] = record_of(flown, rocket, site, rail)
        if split is None:
            this = tip_off.flown_with(inputs, rocket)
            if carried is None:
                carried, flown_symmetric = this, flown
                plural, _ = fin_set_of(rocket, name)
            elif this != carried:
                fail(f"{name}, {kind}: the flight did not carry the symmetric flight's rocket")
        if kind == "thrust_tilt":
            level, _, _ = fly(inputs, site, rail, "symmetric", 0.0)
            checked = check_tilted_thrust(name, site, flown_symmetric, level, flown)
        if kind == "one_fin":
            tips = [
                position.z
                for surface, position in rocket.aerodynamic_surfaces
                if isinstance(surface, NoseCone)
            ]
            tip = (tips[0] - rocket.center_of_dry_mass_position) * rocket._csys
            fins = fin_record(name, rocket, split, plural, tip)
        if kind == "one_fin_span_damped":
            ratio = damping_over_barrowmans(name, rocket, split)
            if abs(ratio - 1) > 1e-6:
                fail(f"{name}: the span-damped fins damp a spin {ratio} times what they should")
    buttons = inputs["geometry"]["rail_buttons"]
    declared = declared_recovery(name, rail)
    return {
        "name": name,
        "site": site,
        "rail": rail,
        "button_spacing_m": abs(
            buttons["upper_button_position"] - buttons["lower_button_position"]
        ),
        **({"declared": declared} if declared else {}),
        "body_axes_at_start": dict(zip("xyz", body_axes(flown_symmetric, 0.0))),
        "flown_with": carried,
        "fin_sets": [fins],
        "flights": flights,
        "moved": {
            kind: {"from": base, **moved(flights[base], flights[kind])}
            for kind, base in MEASURED_FROM.items()
        },
    }, checked


def check_case(document, name):
    """The checks alone on one rocket (`check_tilted_thrust`)."""
    inputs = recovery.mass_case(document, name)
    inputs["name"] = name
    site, rail = tip_off.site_and_rail(name, document)
    inputs = without_lag(inputs, rail)
    symmetric, level, tilted = (
        fly(inputs, site, rail, kind, tilt)[0]
        for kind, tilt in (
            ("symmetric", None), ("symmetric", 0.0), ("thrust_tilt", THRUST_TILT_DEG)
        )
    )
    return check_tilted_thrust(name, site, symmetric, level, tilted)


def difference(committed, fresh, where):
    """Where two records first differ, or None where they are the same but for rounding."""
    if isinstance(committed, dict) and isinstance(fresh, dict):
        if committed.keys() != fresh.keys():
            return f"{where}: {sorted(committed.keys() ^ fresh.keys())} on one side only"
        pairs = [(committed[key], fresh[key], f"{where}.{key}") for key in committed]
    elif isinstance(committed, list) and isinstance(fresh, list):
        if len(committed) != len(fresh):
            return f"{where}: {len(committed)} entries, not {len(fresh)}"
        pairs = [(a, b, f"{where}[{k}]") for k, (a, b) in enumerate(zip(committed, fresh))]
    elif all(type(one) in (int, float) for one in (committed, fresh)):
        if abs(committed - fresh) <= max(SAME, SAME_FRACTION * abs(fresh)):
            return None
        return f"{where}: {committed} committed, {fresh} now"
    else:
        return None if committed == fresh else f"{where}: {committed} committed, {fresh} now"
    return next(filter(None, (difference(*pair) for pair in pairs)), None)


def compare(document):
    """Flies `CHECKED` again and stops unless the committed file has those flights."""
    committed = json.loads(FIXTURE.read_text())
    digest = hashlib.sha256(Path(recovery.MASS_FIXTURE).read_bytes()).hexdigest()
    if committed["mass_fixture"]["sha256"] != digest:
        fail(f"{FIXTURE} was flown from another {recovery.MASS_FIXTURE}")
    cases = {case["name"]: case for case in committed["cases"]}
    if list(cases) != [case["name"] for case in document["cases"]]:
        fail(f"{FIXTURE} has other rockets than {recovery.MASS_FIXTURE}")
    for name in CHECKED:
        fresh, _ = fly_case(document, name)
        apart = difference(cases[name], json.loads(json.dumps(fresh)), name)
        if apart:
            fail(f"{FIXTURE} is not this run's: {apart}")
    print(f"asymmetry.py {COMPARE_FLAG}: {' and '.join(CHECKED)} fly as {FIXTURE} says")


FIELDS = {
    "body_axes_at_start": "the body's x, y and z axes on the rail, each as [east, north, up]; x "
                          "and y are the axes the errors are set in",
    "flown_with": "what every flight carried, as tip_off.py records it; normal_force is the "
                  "symmetric flight's, with the fin set whole",
    "fin_sets.angle_rad": "fin k's angle about the body's axis from +x toward +y, from RocketPy's "
                          "rotation matrix; equal to the design's base_angle_rad + 2 pi k / count",
    "fin_sets.rocketpy_angular_position_deg": "the same fin's angular_position in RocketPy, "
                                              "measured from +y: 90 deg less",
    "fin_sets.cant_deg": "fin k's cant in each flight. Measured at zero angle of attack, a "
                         "positive cant pushes the fin along (sin angle, -cos angle, 0) in the "
                         "body, toward decreasing angle: clockwise seen from ahead of the nose, "
                         "a negative moment about +z",
    "fin_sets.force_slope_per_rad": "one fin's force per radian of cant at zero angle of attack, "
                                    "over dynamic pressure and the rocket's reference area (pi "
                                    "reference_radius_m squared), at each mach. The force is along "
                                    "the turned fin's normal: cos(cant) of it across the body, "
                                    "sin(cant) toward the tail. RocketPy gives the fin the same "
                                    "slope for cant as for angle of attack",
    "fin_sets.cp_station_m": "the straight fin's center of pressure, aft of the nose tip, at each "
                             "mach; RocketPy's does not move with Mach number",
    "fin_sets.cp_radius_m": "the same point's distance from the axis",
    "fin_sets.roll_moment_factor": "RocketPy multiplies the fin's rolling moment, force times "
                                   "cp_radius_m, by this",
    "fin_sets.roll_damping_over_barrowmans": "the moment that damps a slow spin of RocketPy's "
                                             "separate fins at zero angle of attack, over "
                                             "Barrowman's integral along their span: the same at "
                                             "every Mach number",
    "flights.lower_button_leaves": "the state where the lower button leaves the rail, as "
                                   "tip_off.py records it",
    "flights.burnout": "at the motor's burn-out time: the velocity [east, north, up], the unit "
                       "vector toward the nose [east, north, up], and the body rates about "
                       "[x, y, z]",
    "flights.angle_of_attack": "over the first second after the lower button leaves, read every "
                               "millisecond: its largest value and when, and its value after 0.5 s "
                               "and 1 s; at the center of dry mass, whose velocity RocketPy "
                               "integrates, and at the point of the body at the center of gravity",
    "moved": "the flight less the one named in `from`",
    "moved.burnout_direction_east": "the change of the velocity's unit vector at burnout, its east "
                                    "part; burnout_direction_north is the north part",
    "moved.burnout_turn_deg": "the angle between the two velocities at burnout",
}


def main():
    arguments = sys.argv[1:]
    checking = CHECK_FLAG in arguments
    keep = {argument for argument in arguments if argument != CHECK_FLAG}
    commit = tip_off.pinned_commit()
    tip_off_phase_follows()
    document = recovery.mass_fixture()
    if COMPARE_FLAG in arguments:
        if arguments != [COMPARE_FLAG]:
            fail(f"{COMPARE_FLAG} takes nothing beside it")
        compare(document)
        return
    names = [case["name"] for case in document["cases"]]
    if keep - set(names):
        fail(f"unknown case(s): {sorted(keep - set(names))}")
    cases, checks = [], []
    for name in names:
        if keep and name not in keep:
            continue
        if checking:
            checks.append(check_case(document, name))
            continue
        case, checked = fly_case(document, name)
        cases.append(case)
        checks.append(checked)
        print(f"asymmetry.py: {name}", file=sys.stderr)
    angular, acceleration = (max(column) for column in zip(*checks))
    if checking:
        print(f"asymmetry.py {CHECK_FLAG}: {len(checks)} rockets: with the thrust tilted "
              f"{THRUST_TILT_DEG} deg the angular acceleration is the hand calculation's to "
              f"{angular:.1e} of itself and the sideways acceleration to {acceleration:.1e} "
              "m/s^2, free and on the lower button; with no tilt the edited equations fly the "
              "symmetric flight bit for bit")
        return
    json.dump(
        {
            "oracle": f"rocketpy develop at {commit} (pull request #1217's merge)",
            "generator": "validation/oracles/rocketpy/asymmetry.py",
            "command": COMMAND,
            "evaluation": "What small build errors move: each example rocket flown in still air "
                          "with the tip-off phase on, symmetric and with one error at a time; "
                          "moved is each flight less the one it is measured from",
            "equations": "as the pinned commit has them, which carry pull requests #1196's and "
                         "#1188's corrections (tip_off.py). The thrust_tilt flight alone adds "
                         "the tilt to u_dot_generalized: the thrust becomes T (sin d, 0, cos d) "
                         "in the body and its moment about the center of dry mass, r_nozzle x F, "
                         "is added; the tip-off phase takes both from there. On the rail, with "
                         "both buttons on, the thrust along it stays T",
            "sizes": {
                "thrust_offset_m": THRUST_OFFSET_M,
                "cg_offset_m": CG_OFFSET_M,
                "thrust_tilt_deg": THRUST_TILT_DEG,
                "fin_cant_deg": FIN_CANT_DEG,
            },
            "flown": {
                "symmetric": "nothing off the axis",
                "thrust_offset": "the thrust line moved toward body +x, parallel to the axis "
                                 "(Rocket.add_thrust_eccentricity)",
                "cg_offset": "the center of gravity moved toward body +x, wet and dry alike and "
                             "the inertia unchanged (Rocket.add_cm_eccentricity): the thrust and "
                             "the air's forces keep to the airframe's axis",
                "thrust_tilt": "the thrust turned toward body +x about the nozzle exit",
                "individual_fins": "the fin set as separate straight fins "
                                   "(rocketpy.TrapezoidalFin)",
                "fin_trim": "separate fins, fin k canted fin_cant_deg * cos(angle_k - angle_0)",
                "one_fin": "separate fins, fin 0 alone canted fin_cant_deg",
                "one_fin_span_damped": "one_fin with its spin damped by Barrowman's integral "
                                       "along the fins' span, and not at each fin's one center "
                                       "of pressure",
            },
            "checks": {
                "angular_acceleration_miss": angular,
                "acceleration_miss_m_s2": acceleration,
                "no_tilt": "the edited equations with no tilt fly every symmetric flight again "
                           "bit for bit",
            },
            "drag": {"declared_cd0": flight.DECLARED_CD0},
            "solver": flight.SOLVER,
            "mass_fixture": {
                "file": recovery.MASS_FIXTURE,
                "sha256": hashlib.sha256(Path(recovery.MASS_FIXTURE).read_bytes()).hexdigest(),
                "generator": document["generator"],
                "thrust_curves": document["thrust_curves"],
            },
            "environment": {
                "python": platform.python_version(),
                "numpy": np.__version__,
                "scipy": importlib.metadata.version("scipy"),
            },
            "fields": FIELDS,
            "cases": cases,
        },
        sys.stdout,
        indent=1,
    )
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
