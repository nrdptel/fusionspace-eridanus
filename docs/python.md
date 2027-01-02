# Python

Fly a rocket from Python with the `fusionspace-hpr` package, once or as a Monte Carlo run, and get
its recording back as NumPy arrays.

The `fusionspace-hpr` package has the same four types as the Rust [builder](the-builder.md): an
`Environment`, a `Motor`, a `Rocket` and a `Flight`. You describe the rocket part by part from the
nose back, or read it from a design file. Then you fly it from a rail: once, or many times with
its inputs scattered, as a `MonteCarlo` run.

A flight's metrics come back as numbers and dictionaries. Its recording and a run's flights come
back as [NumPy](https://numpy.org/) arrays. You need Python 3.10 or later and some familiarity
with it. `pip install fusionspace-hpr` installs it ([Install it](#install-it)).

> **How far to trust it.** The package adds no physics. Each call hands its numbers to the Rust
> builder and returns what that returns. So a flight made in Python runs the same code as one the
> Rust builder makes from the same numbers.
>
> A test builds [The builder](the-builder.md)'s example rocket in Python and matches every digit
> that Rust example prints
> ([`test_prints_what_the_rust_example_prints`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_builder.py)).
> Digits beyond those printed can differ between a release and a debug build.
>
> Because the code is the same, what that page and [Accuracy](accuracy.md) say about the numbers
> holds here too. The rocket below has never been flown for real, so no flight checks it. Where it lands in a wind is
> the least certain number of all.

On two of RocketPy's example rockets, HPR Sim's drift and RocketPy's differ by 5 to 17%
([Getting started](getting-started.md#accuracy-of-these-numbers) explains why).

The package is new and covers less than the Rust library ([What is not here yet](#what-is-not-here-yet)). If you
bring a design file, the gap that matters most is that a `.ork` configuration with a stage
separation to fly is refused. The package also doesn't fetch a missing thrust curve from
ThrustCurve.org, as `hpr sim` does. So a configuration whose motor has no curve in the file or the
bundled catalog is refused too ([A design from a file](#a-design-from-a-file)). The package is built and tested on Linux, macOS
and Windows. It's published on PyPI, Python's package index, as `fusionspace-hpr`.

## First steps

Install the package, fly a first rocket, and read its recording.

### Install it

`pip install fusionspace-hpr==0.2.3` installs release 0.2.3 from PyPI, with NumPy. One wheel
serves CPython 3.10 and later on each of six systems: Linux on x86-64, Linux on 64-bit ARM, Macs
with Apple silicon, Intel Macs and Windows on x86-64, and CPython 3.11 and later on Windows on ARM.
The Linux wheels need glibc 2.17 or later. On any other system, or on Linux with an older glibc,
pip builds the source package, which needs Rust
([Install a release](getting-started.md#install-a-release)).

A wheel downloaded from [the releases page](https://github.com/nrdptel/fusionspace-eridanus/releases)
installs by its path, such as `pip install ./fusionspace_hpr-0.2.3-cp310-abi3-macosx_11_0_arm64.whl`.
After `from fusionspace import hpr`, `hpr.__version__` gives the version installed.

This page describes the `main` branch, which may hold changes made since release 0.2.3
([which version these pages describe](getting-started.md#which-version-these-pages-describe)).
If you have an older release, install 0.2.3. Before it, the `FlightLog` can read an apogee too low, with no
warning, from [a log whose barometer stops](physics/log-readings.md#a-sensor-that-stays-at-one-height), from
[a logger that slows down before the top](physics/log-readings.md#a-log-that-slows-before-its-top), or from
[an RRC3's CSV file](physics/log-readings.md#before-the-first-sample). Before it, a motor named with its delay
in seconds, such as `G12-5`, could also fly another motor. The `FlightLog` of 0.2.0 and 0.2.1 can also read a log that
misses part of the flight wrong, with no warning
([a gap in the heights](physics/log-readings.md#a-gap-in-the-heights)). With no gap, it
can read a descent too slow after a landing above the pad or from a logger that slows as it lands,
and burnout seconds late from a charge's jolt near the top. 0.2.0's flights have no
`tip_off_speed_m_s`, the speed that some competitions' minimums count
([rail exit speed](stability-for-certification.md#rail-exit-speed)). In 0.1.0,
`flight.issue_warnings` also lacks issues
[#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290) and
[#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198), which warn that the flight
margin may read high from Mach 0.6 and past Mach 0.8, and it has no `FlightLog` or `log.fit`.

You can also build it from this repository. You need the Rust toolchain
from [Getting started](getting-started.md) and [maturin](https://www.maturin.rs/), the tool that
builds Python packages from Rust. From the repository's root, make a
[virtual environment](https://docs.python.org/3/library/venv.html) and build into it:

```bash
python3 -m venv .venv
source .venv/bin/activate          # on Windows: .venv\Scripts\activate
pip install maturin
maturin develop --release --manifest-path crates/hpr-py/Cargo.toml
```

`maturin develop` builds the package and installs it into the environment, with NumPy. It links
the environment to the build, so after a change to the Rust code, run it again.

To install elsewhere, build a *wheel* instead, the file `pip install` takes:
`maturin build --release --manifest-path crates/hpr-py/Cargo.toml` writes it to `target/wheels/`.
One wheel serves every CPython (the standard Python) from 3.10 on (tested on 3.10 and 3.13), on
the operating system and processor that built it. `scripts/python-tests.sh` builds one and runs the package's tests on it,
which needs [uv](https://docs.astral.sh/uv/).

The package's distribution name, the one `pip` lists, is `fusionspace-hpr`, and it imports as
`fusionspace.hpr`. The examples here write `from fusionspace import hpr`, so the rest of the code
says `hpr.Rocket`, `hpr.Flight` and so on. `import fusionspace.hpr as hpr` does the same.
`fusionspace` is a namespace that other FusionSpace packages can share; it holds nothing itself.

### A first flight

This builds a simpler version of the rocket in [Your own rocket](your-own-rocket.md) and
[The builder](the-builder.md). It's a 54 mm (2.1 in) airframe with an ogive nose, three fins and a
Cesaroni H54. Its recovery bay here is a point mass, and its nose has no shoulder. It flies from a
1.8 m (5.9 ft) rail leaning 5° into a west wind of 5 m/s (11 mph). The motor's ejection charge opens a
parachute at the end of its [ejection delay](glossary.md#ejection-delay).

```python
from fusionspace import hpr

environment = hpr.Environment(32.99, -106.97, 1400.0, wind_speed_m_s=5.0, wind_from_deg=270.0)

rocket = hpr.Rocket("My 54 mm rocket", 0.0563)
rocket.add_nose("ogive", 0.22, "abs", wall_m=0.0015)
rocket.add_tube(0.9, 0.00115, "kraft_phenolic")
rocket.add_motor_tube(0.2, 0.029, 0.001, "kraft_phenolic", overhang_m=0.005)
rocket.add_fins(
    3,
    root_chord_m=0.1,
    tip_chord_m=0.04,
    span_m=0.045,
    sweep_m=0.05,
    thickness_m=0.003175,
    material="birch_plywood",
    cross_section="rounded",
)
rocket.add_mass(0.2, position="top", offset_m=0.07, name="recovery bay")
rocket.set_motor(hpr.Motor.from_catalog("H54", delay_s=10.0))
rocket.add_parachute("parachute", diameter_m=0.9, trigger="motor_delay")

print(f"Stability at liftoff: {rocket.static_margin_cal(0.0):.2f} calibers")

flight = hpr.Flight(rocket, environment, 1.8, inclination_deg=85.0, heading_deg=270.0)
print(f"Apogee:    {flight.apogee_m:.1f} m at {flight.apogee_time_s:.2f} s")
print(f"Top speed: {flight.max_speed_m_s:.0f} m/s (Mach {flight.max_mach:.2f})")
landing = flight.landing
print(f"Landing:   {landing['distance_m']:.0f} m from the pad, descending at {landing['descent_rate_m_s']:.1f} m/s")
```

It prints:

```text
Stability at liftoff: 2.09 calibers
Apogee:    1074.3 m at 13.33 s
Top speed: 187 m/s (Mach 0.56)
Landing:   842 m from the pad, descending at 4.6 m/s
```

Line by line:

- `Environment` takes the launch site's latitude and longitude in degrees (longitude positive
  east, so negative in the Americas) and its elevation in meters. The air is the
  [US Standard Atmosphere 1976](physics/atmosphere.md). On a day warmer than it at the site, the
  rocket can climb higher than the apogee given. From an elevation of 1,400 m (4,593 ft),
  [`hpr sim`'s 54 mm (2.1 in) example](cli.md#a-hot-or-cold-day) climbs about 1,790 m (5,870 ft)
  on a 35 °C (95 °F) day, against 1,680 m (5,510 ft) in standard air. Give the
  pad's air as `temperature_c=` and `pressure_hpa=`, as `hpr sim`'s `--temperature` and
  `--pressure`; either one is the standard's where it isn't given, and the standard is shifted to
  pass through them. The wind is the same at every height, and blows **from** `wind_from_deg`,
  clockwise from north. By day it blows harder aloft than at the field. So a handheld reading near
  2 m (6.6 ft), flown at every height, puts a dual-deploy descent's drift 34% to 59% short over
  open land by the measured sites' medians, and 51% to 64% short under an overcast sky ([a ground
  reading flown at every height](physics/wind.md#a-ground-reading-flown-at-every-height)). A landing
  area drawn from it is too small. `hpr sim` says so beside `--wind`; Python doesn't.
- `Environment(...)` raises `HprError` for a longitude outside −180 to 180, as `hpr sim` refuses
  one. The Rust library would wrap it, so a slip such as `-1069.7` would put the site at 10.3° E.
- `Rocket` takes a name and the airframe's outside diameter, m.
- The nose is a [tangent ogive](glossary.md#tangent-ogive) 0.22 m (8.7 in) long, of ABS, hollow
  with a 1.5 mm (0.059 in) wall. The tube is 0.9 m (35.4 in) long with a 1.15 mm (0.045 in) wall. The motor tube is 0.2 m
  (7.9 in) long, with a 29 mm (1.1 in) bore and a 1 mm (0.039 in) wall.
- Parts go on from the nose back: the nose, then tubes. Fins, a motor tube and masses go on or in
  the tube before them.
- Each part names its material by an id from the built-in list, `hpr.materials()`. It takes its
  mass from its shape and that material's density.
- The fins' lengths are named, so a swap shows in the call. They're the root chord, tip
  chord and span, and the sweep. The sweep is how far aft of the root's leading edge the tip's is.
- `Motor.from_catalog` finds one of the [924 bundled motors with a curve](physics/motor.md#the-whole-catalog)
  by its name. It doesn't take the delay from the designation (the H54's full one is 168H54-10A).
  So give it as `delay_s`: a parachute opened by the motor needs one. A delay typed after the name,
  as in `"H128W-14"`, raises an error that names what it could mean. A motor whose bundled file
  is more than 1% from ThrustCurve.org's figures, or that fails a
  [mass check](physics/motor.md#the-whole-catalog), still flies. `from_catalog` issues a `UserWarning` for each problem (it doesn't stop the script), and
  the motor's `warnings` keeps them. Check such a file against the maker's data.
  `Motor.from_file` reads a RASP [`.eng`](format/eng.md) or RockSim [`.rse`](format/rse.md) file,
  and warns the same way of what looks wrong in it, such as a curve that doesn't end at zero thrust.
  It refuses a file of two motors it can read. If it can read only one, it takes that one and warns
  that an entry was left out. That entry may be the rest of the same curve, split off by a stray
  comment line. The motor is then cut short, and its impulse and the apogee read low. Compare the
  motor's total impulse with its certified figure before you trust the apogee.
- `static_margin_cal(0.0)` is the static stability margin at ignition (0 s), with the air at
  Mach 0 as `hpr sim` and `Flight.summary` take it. A second argument sets the Mach number:
  `static_margin_cal(0.0, 0.3)` reads a few hundredths of a caliber higher, as the fins' lift
  grows with the Mach number below Mach 0.8. On a rocket with one fin set behind another it gives the
  margin's low end, as the margin reads high there. `margin()` gives both, the low end in
  `low_end` ([A fin set behind another](physics/aero.md#a-fin-set-behind-another)).
- `Flight` flies the rocket as soon as it is made. The rail is 1.8 m (5.9 ft) long and leans
  `inclination_deg` above the horizon, 90 by default, toward `heading_deg`, clockwise from north.
- The landing's `descent_rate_m_s` is how fast it comes down. Its `ground_hit_speed_m_s` is
  faster, as it adds the wind's drift.

The stability margin is the distance from the
[center of gravity](glossary.md#center-of-gravity-cg) back to the
[center of pressure](glossary.md#center-of-pressure-cp), in body diameters
([calibers](glossary.md#caliber)). It's 2.09 here. The builder's example takes it at Mach 0.3:
1.92 there, where this rocket's is 2.12.

That example packs its 200 g recovery bay into 15 cm (5.9 in) of the tube. This moves the bay's
center aft, and with it the rocket's center of gravity: about 0.4 calibers less. It also gives the nose a
capped shoulder, which adds mass at the front: about 0.2 calibers more. A test holds both steps to
these sizes
([`test_the_margin_moves_as_the_python_page_says`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_options.py)).

### The recording

A flight is recorded at every step of the [integrator](physics/integration.md), or every
`interval_s` seconds (at least 0.001 s) if you give `Flight` one. Either way there's a row at every
event too. `flight.columns` names the columns, each with its unit, and `flight["name"]` gives one as a NumPy
array. `flight.series` gives them all, as a dictionary of arrays. Continuing from above:

```python
height_m = flight["height_above_ground_m"]
time_s = flight["time_s"]
print(len(flight.columns), "columns:", ", ".join(flight.columns[:3]), "...")
print(f"Highest recorded height: {height_m.max():.1f} m at {time_s[height_m.argmax()]:.2f} s")
for event in flight.events[:4]:
    print(f"{event['kind']:>10} at {event['time_s']:6.3f} s")
```

```text
30 columns: time_s, position_east_m, position_north_m ...
Highest recorded height: 1074.3 m at 13.33 s
   liftoff at  0.001 s
 rail_exit at  0.174 s
   burnout at  3.500 s
   trigger at 13.128 s
```

Of the recording's 30 columns, those tied to a point on the rocket follow one of two. The position,
velocity and acceleration columns are the nose tip's, the origin of the [body
frame](glossary.md#body-frame). The `cg_*` columns, the height, the vertical speed, the airspeed,
the Mach number and the angle of attack are the [center of
gravity's](glossary.md#center-of-gravity-cg). On the pad the tip stands above the center of
gravity, so `position_up_m` reads higher than `cg_up_m`. When the rocket turns, the tip's velocity
differs from the center of gravity's by the turn rate crossed with the arm between them.

| column | what it is | unit |
|---|---|---|
| `time_s` | Time since launch | s |
| `position_east_m`, `position_north_m`, `position_up_m` | Where the nose tip is: east, north and up of the pad, in the [launch frame](glossary.md#launch-frame-enu) | m |
| `velocity_east_m_s`, `velocity_north_m_s`, `velocity_up_m_s` | The nose tip's velocity in the launch frame | m/s |
| `attitude_w`, `attitude_x`, `attitude_y`, `attitude_z` | The [attitude](physics/frames.md#attitude), a unit quaternion that turns the rocket's own axes into the launch frame's | none |
| `body_rate_x_rad_s`, `body_rate_y_rad_s`, `body_rate_z_rad_s` | How fast the rocket turns, about the body frame's axes ($z$ along the rocket, toward the nose) | rad/s |
| `cg_east_m`, `cg_north_m`, `cg_up_m` | Where the center of gravity is, in the launch frame | m |
| `height_above_ground_m` | The center of gravity's height above the pad | m |
| `vertical_speed_m_s` | How fast that height changes: positive going up | m/s |
| `acceleration_east_m_s2`, `acceleration_north_m_s2`, `acceleration_up_m_s2` | The nose tip's acceleration in the launch frame | m/s² |
| `airspeed_m_s` | The center of gravity's speed through the air | m/s |
| `mach` | That airspeed's [Mach number](glossary.md#mach-number) | none |
| `angle_of_attack_rad` | The total [angle of attack](glossary.md#angle-of-attack), at the center of gravity | rad |
| `dynamic_pressure_pa` | The [dynamic pressure](glossary.md#dynamic-pressure) | Pa |
| `axial_coefficient` | The [axial force](physics/frames.md#aerodynamic-angles) coefficient $C_A$, on the reference area | none |
| `thrust_n` | The thrust | N |
| `mass_kg` | The rocket's mass | kg |
| `recovery_drag_area_m2` | The open recovery devices' [drag area](glossary.md#drag-area), zero before the first opens | m² |

The rocket stands on the rail at the start, so the first height isn't zero.

The arrays are read-only copies, so a slip can't change the flight's record. To plot one, hand the
arrays to any plotting library, for example `matplotlib.pyplot.plot(time_s, height_m)`.

`flight.events` lists what happened, in the order it happened. Each event is a dictionary. It
holds its `kind`, the `index` of the parachute or motor it is about, its `time_s`, and the flight's state
then, `sample`. The kinds are `"liftoff"`, `"rail_exit"`, `"burnout"`, `"apogee"`, `"trigger"` (a
parachute's charge fires), `"deployment"` (it is open) and `"ground_hit"`. Here the parachute's
charge fires at 13.13 s: the H54's burn ends at 3.13 s, where its [delay starts](physics/motor.md#delays),
and the delay is 10 s. The rocket is still climbing then.

`flight.landing` is a dictionary of the landing. It holds its `time_s`, `latitude_deg`,
`longitude_deg`, `east_m` and `north_m` of the pad, `distance_m`, `ground_hit_speed_m_s` and
`descent_rate_m_s`. Its `body` says which separated body landed (`None` for a rocket that didn't
come apart). `flight.summary` has every metric of the flight as a dictionary. They're the apogee,
top speed, Mach number and dynamic pressure, the stability margins and the landings, each explained
in [Flight metrics](physics/metrics.md).

`flight.envelope_flags` lists where the flight went past what the simulator's numbers have been
checked for ([the operating envelope](VALIDATION.md#operating-envelope)). It also lists
`"unstable_under_power"` for a static margin, or a margin at the flight's own Mach number, below
zero while a motor burns. Or, where the simulator can give no static margin, it lists
`"unstable_without_margin"` for a pitching moment that turns the rocket away while a motor burns.
[Flight metrics: unstable under power](physics/metrics.md#unstable-under-power) explains both.

Each entry is a dictionary with its `flag`, such as `"beyond_validated_range"`, and the `value`
that raised it. That's a Mach number, an angle of attack in radians, a margin in calibers, or a
pitch-moment slope per radian. On a rocket with one fin set behind another a margin reads high, so
`"unstable_under_power"` also holds the `low_end` of the margin that raised it, the static one or the one at the
flight's own Mach number; read that first. It is `None` for the rest. Each entry also holds its `time_s` and `height_above_ground_m`, and a
`message`. The list is empty for a flight that raises none.

`flight.issue_warnings` lists the known errors in the simulator's drag, stability or flight path
the flight meets ([the list](VALIDATION.md#operating-envelope), and [the descent's](physics/recovery.md#its-warnings)). Each warning is a dictionary
with its `issue` number, such as `67`, its `kind` (`"drag"`, `"stability"` or `"flight"`), and its
`url`. It also holds the flight's `max_mach` and its `time_s`, the `parts` whose shape meets it, and a
`message` saying which way its numbers lean. `flight.to_json()` is the whole record as JSON text.

`flight.notes` lists what the flight's own numbers add. `Flight` raises each note as a
`UserWarning` too, and `MonteCarlo` gives none of them. There are three:

- **The rocket fell with no parachute open.** The aerodynamics hold only at small angles of attack,
  and a rocket falling on its airframe alone can turn to any angle. So its landing time, speed and
  place, and any peak it sets in that fall, are not a prediction. Its speed can read far too slow, as
  can the speed and load at a parachute that opens late. The note comes when no parachute
  opened, or when the first opened more than 1 s after the apogee. When one opened late, it says how
  many seconds the rocket fell. `hpr sim` says the same, and names why nothing opened.
- **A parachute is set to open at an altitude above the apogee.** It opens at the apogee, and the
  note says what an Altus Metrum altimeter and a Jolly Logic Chute Release do then. It's `hpr sim`'s
  note less the height in feet, and, for a parachute added with `add_parachute`, less the sentence
  on OpenRocket's flight of the file
  ([a height above the apogee](physics/recovery.md#a-height-above-the-apogee)).
- **A flight from a warm pad climbs above the air that soundings back.** The apogee can then read
  low.

None of the three is about the fins, which HPR Sim doesn't check for flutter. `hpr sim`, `hpr mc`, `hpr compare` and
`hpr fit` print a note saying so. Python gives none ([When fins flutter](when-fins-flutter.md)). Nor does Python
say when a motor's ejection charge fires that no parachute is set to, which `hpr sim` does. With a
delay that is too short, that charge would open the rocket while it still climbs.

## Files and RocketPy

Fly a design read from a file, and fly RocketPy's example rocket as the validation suite flies it.

### A design from a file

`Rocket.from_file` reads a design instead of building one. The design can be a file in
[the HPR design format](format/hpr.md) (`.hpr` or `.hprz`), an OpenRocket `.ork` file ([`.ork`
design files](format/ork.md)), or a rocket's JSON. It flies the
[motor configuration](glossary.md#configuration) you name, or the file's default one, or its only
one, as `hpr sim` does.

A configuration flies if every motor has a thrust curve, in the file or in the simulator's bundled
catalog, the reader takes its airframe and stages as written, and the reader finds no stage
separation to fly in it. A stage set to separate at apogee, or at a height on the way down, is
not one: that separation belongs to the descent, and the stack flies whole
([When parachutes open and stages separate](format/ork.md#when-parachutes-open-and-stages-separate)).
Otherwise `from_file` raises `HprError` and says why. With the file's own curves and the bundled
catalog, the reader finds 154 of the 170 configurations in the reference library and
OpenRocket's examples it can fly (`cargo xtask ork` counts them). Python flies those of the 154
with no separation to fly. Python can't yet swap in a motor as `hpr sim --motor` does.

A configuration that lights a motor at its stage's separation is refused too. In a rocket's JSON
or an HPR design, that is a motor with `"ignition": {"separation": …}`
([When a motor lights](physics/staging.md#when-a-motor-lights)). Python flies no separation, so
that motor would never light, and the apogee would read low. `from_file` raises `HprError` and
names the motor, as `hpr sim` refuses the same file. To fly such a file from Python, pass
`configuration=` for a configuration whose motors light without a separation, or change that
motor's `ignition` in the file. The Rust library flies the staged flight
([Staging](physics/staging.md#using-it-today)).

A design of several stages that does fly, flies as one stack: no stage drops away, and
`rocket.notes` says so.

A design read from a file flies **without** the parachutes it stores, unless you ask for them
with `recovery=True`. `Rocket.from_file("validation/fixtures/ork/guides/level-1.ork",
recovery=True)` flies the file's devices as `hpr sim` does. Each opens fully at its event, with
the file's drag coefficient or OpenRocket's own ([When parachutes open and stages separate](format/ork.md#when-parachutes-open-and-stages-separate)).

Without that option, add parachutes with `add_parachute`. Until you do, the rocket falls to the
ground unslowed, and its landing numbers mean nothing: `flight.notes` says so. Parachutes added
after `recovery=True` come after the file's, so the file's first is parachute 0 for `released_by`.
Stage separations are never flown.

`rocket.notes` lists what reading the file said. It holds the `.ork` reader's warnings, and notes
a design written by an older version of the format. It also notes what the file holds that isn't
flown, and a file's parachute that never opens in the configuration flown. A file's recovery the
simulator can't fly, such as a device opened by an event it doesn't read, raises `HprError` with
why.

The [design's checks](physics/design.md#checks-and-verification) run on the configuration flown,
as `hpr sim` runs them. Each warning they find ends `rocket.notes` after `design checks: `. One is
a nose that ends narrower than the tube behind it, a step in the body's outline. It's the
finding's own sentence, as `hpr sim` prints it, with two differences. A configuration is named by
its id, the one `from_file` takes, where `hpr sim` gives its label. And for a motor case past its
mount, `hpr sim` adds the static margin with the case where it would stop, which Python leaves
out. A check's error,
such as a motor wider than its mount, makes `Flight` raise `HprError`. Python has no
`--accept-design-errors`, so fix the design. Unlike `hpr sim`, `Flight` also refuses an error in
a configuration that isn't flown.

`from_file` raises every entry of `rocket.notes` as a `UserWarning`, not only the design checks'.
A script sees them without asking, so one that read such a file quietly before now warns.

This one is [RocketPy](glossary.md#rocketpy)'s example rocket, Calisto, from the file the
validation suite uses, with its two parachutes as RocketPy's example gives them. The path is the
repository's, so run it from the repository's root:

```python
calisto = hpr.Rocket.from_file("validation/designs/rocketpy-calisto-tests-motor-at-minus-1.373.json")
calisto.add_parachute("drogue", cd_s_m2=1.0, lag_s=1.5)
calisto.add_parachute("main", cd_s_m2=10.0, trigger="altitude", altitude_m=800.0, lag_s=1.5)
site = hpr.Environment(32.990254, -106.974998, 1400.0)
flight = hpr.Flight(calisto, site, 5.2, inclination_deg=85.0)
print(f"{calisto.configuration}: apogee {flight.apogee_m:.0f} m, landing at {flight.landing['descent_rate_m_s']:.1f} m/s")
```

```text
example: apogee 2826 m, landing at 5.2 m/s
```

This flight uses HPR Sim's own drag, in calm air. The validation suite flies the same design with
HPR Sim's own drag too, in a wind and in RocketPy's atmosphere. There its apogee is 0.105% above
RocketPy's, the closest of the suite's six rockets. HPR Sim's own drag puts the others' apogees
from 11.371% below RocketPy's to 9.381% above
([Whole flights with each code's own drag](accuracy.md#whole-flights-with-each-codes-own-drag),
[same-drag and predicted mode](glossary.md#same-drag-and-predicted-mode)).

### RocketPy's example, flown as the suite flies it

Here Calisto flies again from Python, this time the way the validation suite flies it against
RocketPy. It's for checking HPR Sim against [RocketPy](glossary.md#rocketpy), or for moving a
RocketPy script across. Both codes fly the same drag and the same inputs. So the comparison tests
the rest of the physics: the equations of motion, the atmosphere, the rail and the parachutes. It's
a comparison between two codes, not with a real flight.

Four options make it RocketPy's flight:

- **A drag table.** `DragTable` holds a zero-lift drag coefficient $C_{D0}$ against Mach number, as
  RocketPy's `power_off_drag` and `power_on_drag` do. Its power-on curve is flown while the motor
  burns, its power-off curve the rest of the time. Pass it to a flight as `drag_table=`; it
  replaces the simulator's own drag, and nothing else. `DragTable.from_csv` reads RocketPy's
  two-column drag files.
- **RocketPy's gravity.** `Environment(..., gravity="vertical_taylor")` uses RocketPy's formula
  for gravity instead of HPR Sim's default. Near the ground the two differ in size by about one part
  in $10^8$. But HPR Sim's default also turns with the rocket's position over the ground. On this
  flight the switch moves the apogee by 2 parts in $10^7$ and the landing point by 0.3 m
  (1.0 ft); see [Gravity](physics/gravity.md).
- **One parachute at a time.** RocketPy flies only the last parachute to open, and HPR Sim adds
  together every one that is open. `released_by` is another parachute's number, counted from 0
  in the order they were added. `add_parachute(..., released_by=1)` cuts this one away once the
  second parachute is fully open ([Recovery](physics/recovery.md#triggers-lag-and-release)).
- **No tip-off.** `Flight(..., tip_off=False)` holds the rocket straight until its last rail
  button leaves the rail, then frees it with no turning rate. RocketPy 1.13.0 has no such phase:
  it frees the rocket where its forward button leaves the rail, with no pivot. By default
  HPR Sim lets a rocket with two or more rail guides at different stations, such as Calisto
  with its two buttons, turn about its last one once the one ahead of it has left
  ([Tip-off](physics/flight.md#tip-off)).

Here is an invented table with less drag while the motor burns. Calisto flies it in calm air,
as in the section above, to an apogee of 2,650 m (8,690 ft) above the pad. This short example
passes only the table. HPR Sim's gravity, its parachutes added together and its tip-off phase stay as they are,
so it isn't yet RocketPy's flight. The example file after it, `calisto.py`, sets all four:

```python
table = hpr.DragTable([(0.0, 0.5), (3.0, 0.5)], [(0.0, 0.45), (3.0, 0.45)])
print(f"C_D0 at Mach 0.6: {table.cd0(0.6):.2f} coasting, {table.cd0(0.6, thrusting=True):.2f} burning")
flight = hpr.Flight(calisto, site, 5.2, inclination_deg=85.0, drag_table=table)
print(f"apogee {flight.apogee_m:.0f} m")
```

```text
C_D0 at Mach 0.6: 0.50 coasting, 0.45 burning
apogee 2649 m
```

The example
[`crates/hpr-py/examples/calisto.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/examples/calisto.py)
puts it all together. It's written as notebook cells (`# %%`), which editors such as VS Code run
one at a time. It reads the rocket, the wind, the drag and the parachutes from the repository's
files, then flies them. Then it measures each metric as RocketPy defines it, and not always as
HPR Sim's own summary does:

- RocketPy follows the rocket's [dry center of mass](glossary.md#center-of-dry-mass), its center
  of mass without propellant, and starts that point at ground level. HPR Sim stands the rocket on
  its rail, so its dry center of mass starts 1.250 m (4.10 ft) up (the first line printed below).
  The example subtracts that from every height, and opens the main that much above RocketPy's
  setting of 800 m (2,625 ft).
- RocketPy's rail exit is when its forward rail button leaves the rail, after 3.745 m (12.29 ft) of
  travel (RocketPy's `effective_1rl`). HPR Sim's is when its aft-most rail guide clears the top of
  the 5.2 m (17 ft) rail, after 4.45 m (14.6 ft) of travel. So the example reads RocketPy's off the
  recording.
- RocketPy's flight ends when the dry center of mass is back at its starting height.

Run from the repository's root, `python crates/hpr-py/examples/calisto.py` prints:

<!-- calisto.py prints -->
```text
The dry center of mass starts 1.250 m above the ground.
metric                                  hpr   RocketPy  difference
apogee_agl_m                        2612.68    2612.22      +0.02%
apogee_time_s                         22.87      22.85      +0.07%
max_speed_m_s                        243.54     243.52      +0.01%
max_mach                             0.7321     0.7329      -0.12%
max_acceleration_m_s2                112.35     112.24      +0.10%
max_acceleration_power_on_m_s2       112.35     112.24      +0.10%
rail_exit_speed_m_s                   28.20      28.20      -0.01%
rail_exit_time_s                     0.2945     0.2947      -0.07%
burnout_altitude_agl_m               684.12     684.10      +0.00%
burnout_speed_m_s                    235.63     235.60      +0.01%
flight_time_s                        260.80     260.53      +0.10%
apogee_drift_m                       426.54     426.36      +0.04%
landing_drift_m                     1257.40    1261.50      -0.33%
impact_speed_m_s                     5.4550     5.4560      -0.02%
largest difference 0.33%, within 3%: True
```

Every metric is within 3% of RocketPy's, the widest of [the suite's
gates](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0289-the-2026-10-24-review-the-rocketpy-speed-and-apogee-gates-tightened.md). These are the suite's numbers. A
test holds each to a tolerance of 0.001% of what the suite's report records for the same flight
([`test_calisto.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_calisto.py)).

Because both codes fly the same drag, this says nothing about HPR Sim's own drag, the largest
source of difference. Flying its own drag, HPR Sim puts the suite's six rockets' apogees 11.371%
below RocketPy's to 9.381% above, as the section before says. The drifts differ most here.
Juno III and Bella Lui are two of RocketPy's other example rockets. On them, flown in a wind,
HPR Sim's drift and RocketPy's differ by 5 to 17%
([Getting started](getting-started.md#accuracy-of-these-numbers) explains why).

## Drag, wind and scatter

Fly a drag and a wind you write in Python, and fly a rocket many times with its inputs scattered.

### Drag and wind of your own

A flight can fly a drag and a wind you write as Python functions. They take the place of the
simulator's own drag and the environment's wind. A drag curve from a wind tunnel or another program
is one example, and a wind profile from a weather balloon another.

The simulator calls them as it flies, several times for each time step of its integrator. It
keeps everything else its own: the rest of the aerodynamics, the thrust, the masses and the
atmosphere. They're the Python side of the Rust library's [models of your own](custom-models.md).

> **How far to trust it.** As far as your functions. The simulator checks that each number is
> finite, and that a drag is not negative, but not that it is right.

| Given as | Called as | Returns |
| --- | --- | --- |
| `Flight(..., drag=f)` | `f(mach, thrusting)`, with `thrusting` true while a motor burns | the whole rocket's zero-lift [drag coefficient](glossary.md#drag-coefficient) $C_{D0}$, on its reference area (the largest body diameter's circle) |
| `Environment(..., wind=f)` | `f(height_m)`, the height above sea level in meters, not above the launch site | the air's velocity `(east_m_s, north_m_s)`, as a tuple, list or array |

Three things about the drag number, as for a Rust drag model:

- It is not rescaled. A `DragTable` can carry the diameter it was measured on; a function's
  number must already be on the rocket's reference area.
- At an angle of attack the simulator scales it, as it scales its own.
- Under a parachute the drag is the parachute's, not the function's.

The wind's two numbers are the way the air moves, so a wind from the west is `(+speed, 0)`. That's
the opposite of `wind_from_deg`, which names where the wind comes from.

Here the drag rises through Mach 0.8 to 1.1 and is a chosen 10% lower under power, and the wind
strengthens with height:

```python
def drag(mach, thrusting):
    """0.5 below Mach 0.8, rising to 0.8 by Mach 1.1; 10% less while the motor burns."""
    rise = min(max((mach - 0.8) / 0.3, 0.0), 1.0)
    cd0 = 0.5 + 0.3 * rise
    return 0.9 * cd0 if thrusting else cd0


def wind(height_m):
    """From the west, 3 m/s at the 1400 m site, 1 m/s stronger every 100 m above it."""
    above_m = max(height_m - 1400.0, 0.0)
    return (3.0 + above_m / 100.0, 0.0)


windy = hpr.Environment(32.99, -106.97, 1400.0, wind=wind)
flight = hpr.Flight(rocket, windy, 1.8, drag=drag)
print(f"apogee {flight.apogee_m:.0f} m, landed {flight.landing['east_m']:.0f} m east")

table = hpr.DragTable([(0.0, 0.5), (3.0, 0.5)])
same = hpr.Flight(rocket, windy, 1.8, drag=lambda mach, thrusting: 0.5)
print(same.apogee_m == hpr.Flight(rocket, windy, 1.8, drag_table=table).apogee_m)


def refuses(mach, thrusting):
    if mach > 0.3:
        raise LookupError("no drag measured past Mach 0.3")
    return 0.5


try:
    hpr.Flight(rocket, windy, 1.8, drag=refuses)
except LookupError as error:
    print(type(error).__name__, error)
```

```text
apogee 1107 m, landed 1946 m east
True
LookupError no drag measured past Mach 0.3
```

A function that always returns the same number flies as a drag table of that number does. With a
constant such as 0.5 the two agree to the last digit. With some, such as 0.3 or 0.45, they differ
in the eleventh, because the table's interpolation rounds its own constant.

A function that raises stops the flight, and `Flight` raises its exception unchanged, with its
type and traceback. That holds even for an exception at a trial step.

The integrator tries a step, and when a model refuses, it would normally retry with a shorter one.
It asks at speeds and heights a little past the flight's own. The landing's search, for one, asks
the wind a few meters below the ground. So a function that refuses past its data wants some margin.

A function can't be given alongside its constant counterpart. `drag` with `drag_table`, or `wind`
with `wind_speed_m_s` or `wind_from_deg`, raises `hpr.HprError`. So does something that can't be
called, a drag coefficient that is negative or not finite, or a wind that isn't finite. An answer
of the wrong type, such as a string, raises Python's `TypeError`.

Each call takes Python's global interpreter lock. So a flight with a Python function runs slower
than one without, and flights in other threads wait while it calls. The functions should give the
same answer to the same question, or a flight can't be repeated.

### Monte Carlo

A [Monte Carlo](glossary.md#monte-carlo) run flies the rocket many times, to show how far the
apogee and the landing spread. Each time, its uncertain inputs are drawn afresh about their planned
values. [Monte Carlo dispersion](monte-carlo.md) explains the method and how to choose the numbers.

`hpr.MonteCarlo` takes the rocket, the site and the rail as `Flight` does (a vertical rail by
default). It also takes how many flights to fly (100 by default) and a [seed](glossary.md#seed) (0
by default). And it takes one [standard deviation](glossary.md#standard-deviation) for each input
to scatter. That's a fraction for a share (`impulse_sd_fraction=0.03` is 3%), degrees for an angle,
and meters or seconds otherwise. An input left out isn't scattered.

Like `Flight`, it flies as soon as it's made, with its flights spread over the computer's cores.
Press Ctrl-C to stop a run made on Python's main thread. It ends with `KeyboardInterrupt` and no
results, once the flights being computed have finished.

In release 0.2.2 and older:

- **Ctrl-C doesn't stop a run.** The `KeyboardInterrupt` comes after the last flight.
- **A run hangs, with no message,** in a process forked after its parent flew one. `multiprocessing` forks by
  default on Linux up to Python 3.13. Call `multiprocessing.set_start_method("spawn")` under
  `if __name__ == "__main__":`, before the first `Pool`.

The spread it shows is only as good as the standard deviations you give and the simulator's flight
models. Those models aren't yet checked against repeated real flights ([Accuracy](accuracy.md)).
Where a rocket lands in a wind is the least certain number of all.

The run reads as a dictionary of NumPy arrays, one value a flight. The arrays hold what each flight
drew (`motor_1_impulse_scale`, `drag_scale` and the rest) and what it came to (`apogee_m`,
`landing_distance_m`, `max_mach` and the rest). `run.columns` lists them, in the order of
[`hpr mc --export`](cli.md#hpr-mc)'s CSV columns. This flies a level 1 certification rocket's
`.ork` design 200 times from a 1.5 m (4.9 ft) vertical rail. It flies its default motor
configuration, with the parachute stored in its file (`recovery=True`,
[A design from a file](#a-design-from-a-file)):

```python
import numpy

level_1 = hpr.Rocket.from_file("validation/fixtures/ork/guides/level-1.ork", recovery=True)
windy = hpr.Environment(0.0, 0.0, 0.0, wind_speed_m_s=4.0, wind_from_deg=270.0)
run = hpr.MonteCarlo(
    level_1, windy, 1.5, runs=200, seed=2026,
    mass_sd_fraction=0.02, drag_sd_fraction=0.05, impulse_sd_fraction=0.03,
    wind_sd_fraction=0.25, wind_from_sd_deg=15.0,
)
apogee = run.spread("apogee_m")
print(f"{run.flown} of {run.runs} flights flown, {run.failed} failed")
print(f"apogee: mean {apogee['mean']:.0f} m, 5% to 95% "
      f"{apogee['p05']:.0f} to {apogee['p95']:.0f} m")
print(f"mean landing: {numpy.nanmean(run['landing_east_m']):.0f} m east of the pad")
```

```text
200 of 200 flights flown, 0 failed
apogee: mean 1047 m, 5% to 95% 979 to 1113 m
mean landing: 816 m east of the pad
```

The command line flies the same run: `hpr mc validation/fixtures/ork/guides/level-1.ork --runs
200 --seed 2026 --wind 4 --wind-from 270 --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03
--wind-sd 0.25 --wind-from-sd 15`. `run.to_csv()` returns the text `hpr mc --export` writes.

A test holds the two equal
([`test_a_run_is_hpr_mcs_bit_for_bit`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_montecarlo.py)).
It flies 40 flights of this design with all fifteen inputs scattered. It finds every number of
every column equal, bit for bit, and the two CSV texts equal byte for byte. That holds on one
platform, with both built in release mode (`maturin develop --release`, `cargo build --release`).
A debug build's last digits can differ.

`MonteCarlo` issues a `UserWarning` for each standard deviation the run knows changes no flight,
as `hpr mc` warns of it: `wind_sd_fraction` or `wind_from_sd_deg` when the environment's wind is
calm at every height, `delay_sd_s` when no recovery device or separation fires on a motor's timed
ejection delay, `deployment_lag_sd_s` when no recovery device deploys, and `fin_angle_sd_deg` when
the airframe has no flat fins. A wind function is
never taken as calm. The warnings come once the run has flown.

A flight that fails, such as one whose drawn mass is negative, is counted and kept, never
dropped. `run.failed` counts them. `run.failures` groups them by why, a dictionary each: `at`,
`"inputs"` or `"flight"`; `reason`; `count`; and `first_index`, the first one's row. The
`outcome`, `failed_at` and `reason` columns say which they were.

A failed flight's figures are NaN. `run.spread(name)` takes a column of numbers, such as
`"apogee_m"` or `"landing_distance_m"`, and returns a dictionary of its spread over the flights
that have a value: `attempted`, `count`, `mean`, `standard_deviation`, `min`, `p05`, `p50`, `p95`
and `max`. NumPy's `nanmean` and `nanpercentile` give the same figures to rounding. Both leave
the failed flights out, so if those would have flown highest, `p95` reads low.

The dictionary also has `p05_counting_missing` and `p95_counting_missing`: the 5% and 95% with
each failed flight placed past that end, the worst case they allow
([Failed flights are counted](monte-carlo.md#failed-flights-are-counted)). Each is `None` when
every flight has a value, and `-inf` (the 5%) or `inf` (the 95%) when too many failed for the
run to bound it. So check for `None` before formatting one.

`upper_95_95` is the [95/95 bound](monte-carlo.md#failed-flights-are-counted): with 95%
confidence, at least 95% of the flights the same scatter could give lie at or below it. It is
`None` under 59 flights and `inf` when too many failed for the run to give it. `lower_95_95` is the
same on the low side, for a stability margin, and `-inf` when too many failed. `missing_up_to`
is the most of all such flights that may have no value, at 95% confidence, and each of
`run.failures` has `up_to`, the same bound on the flights that failed for its reason.

A spread carries no mark where its flights are no prediction. The `flags` column names what each
flight raised: one with `unstable_under_power` or `unstable_without_margin` was unstable under power.
`hpr mc` also marks the landings of flights with no parachute open soon after apogee, and the package
does not.

`run.nominal` is the flight with nothing scattered, as `Flight.summary` gives it, and
`run.dispersion` the standard deviations given, by name. `run.issue_warnings` lists the known
issues the nominal flight meets, as `Flight.issue_warnings` does. `run.issue_counts` lists those
any flight meets, the ones `hpr mc` warns of: each with `flights`, how many scattered flights meet it, and
`nominal`, whether the nominal one does.

The fifteen inputs, each named for its unit:

| argument | one standard deviation of |
|---|---|
| `mass_sd_fraction` | each stage's mass without its motors, as a fraction of it |
| `cg_sd_m` | each stage's center of mass along the axis, m |
| `drag_sd_fraction` | the rocket's zero-lift drag coefficient, as a fraction of it: the simulator's own, a `drag_table`'s or a `drag` function's |
| `impulse_sd_fraction` | each motor's total impulse, as a fraction of it; its propellant mass scales with it |
| `burn_time_sd_fraction` | each motor's burn time, as a fraction of it, at the same impulse |
| `delay_sd_s` | each motor's ejection delay, s |
| `wind_sd_fraction` | the wind's speed at every height, as a fraction of it |
| `wind_from_sd_deg` | the wind's direction, degrees |
| `inclination_sd_deg` | the rail's angle above the horizon, degrees |
| `heading_sd_deg` | the rail's heading, degrees |
| `deployment_lag_sd_s` | each parachute's lag after its trigger, s |
| `cg_lateral_sd_m` | each stage's center of mass off the axis, along each of two cross axes, m |
| `thrust_tilt_sd_deg` | each motor's thrust off the axis, toward each cross axis, degrees |
| `thrust_offset_sd_m` | each motor's thrust line off the axis, along each cross axis, m |
| `fin_angle_sd_deg` | each flat fin's own angle error, degrees; a pod's fins and tube fins take none ([A rocket built a little off](physics/asymmetries.md)) |

A `drag` or `wind` function of your own is called from every flight of the run, one call at a
time. An exception it raises stops the run, and `MonteCarlo` raises it. The calls come in no set
order, so a run repeats bit for bit only if the function's answer depends on its arguments alone.
A run takes 1 to 100,000 flights. A standard deviation that is negative or not finite raises
`hpr.HprError`, named by its argument.

## Reference and limits

The errors the package raises, how it names values and units, every call it has, and what it can't do yet.

### When something is wrong

A value out of its range, a part out of order, or a motor or material that isn't there raises
`hpr.HprError`. It's a kind of `ValueError`, and it carries the library's own message. An argument
that doesn't apply raises it too, such as a `canopy` beside a `cd_s_m2`:

```python
try:
    hpr.Motor.from_catalog("Z9000")
except hpr.HprError as error:
    print(error)
```

```text
no motor in the bundled catalog matches `Z9000`
```

### Names and units

Every argument and attribute that carries a unit names it, as the Rust API does: `length_m`,
`mass_kg`, `apogee_m`, `max_speed_m_s`, `wind_from_deg`. The units are SI's, except for an
angle in degrees and the pad's air, in °C (`temperature_c`) and hPa (`pressure_hpa`). An
angle you give is in degrees: `latitude_deg`, `wind_from_deg`,
`inclination_deg`, `heading_deg`, `cant_deg` and the Monte Carlo's `*_sd_deg`. An angle you get
back is in radians, such as `angle_of_attack_rad`, an angle of attack in `envelope_flags` and a
Monte Carlo run's `wind_turn_rad`. A landing's `latitude_deg` and `longitude_deg` stay in degrees,
as does a wind's `from_deg` in what `log.fit` returns. So do a flight log's `channels`:
an angle is in degrees and a turn rate in degrees per second, as each one's `unit` says.

The names in this table are strings, in any case. A space or hyphen is allowed
where the name has an underscore. A material's name, and `log.fit`'s `height_reads`, are taken only
as they're written:

| argument | the choices |
|---|---|
| a nose's or transition's `shape` | `"conical"`, `"ogive"`, `"elliptical"`, `"power_series"`, `"parabolic_series"`, `"haack"` ([Shapes](physics/shapes.md)). `parameter` is an ogive's radius ratio (1, a tangent ogive, by default), a Haack series' $C$ (0, the von Kármán, by default), and a power series' exponent or a parabolic series' $K$, which those two need |
| fins' `cross_section` | `"square"` (the default), `"rounded"`, `"airfoil"` |
| a part's `position` | `"top"`, `"middle"`, `"bottom"` or `"after"` the tube it is in, then `offset_m` aft of that. A mass is at the top by default; fins and a motor tube sit flush with the tube's aft end |
| a parachute's `trigger` | `"apogee"` (the default); `"altitude"` with `altitude_m`, on the way down past that height above the pad; `"time"` with `time_s` after launch; `"motor_delay"` with `motor`, the motor's number (0, the first, by default) |
| a parachute's `canopy` | `"flat_circular"` (the default), `"conical"`, `"biconical"`, `"triconical"`, `"extended_skirt10_flat"`, `"extended_skirt14_full"`, `"hemispherical"`, `"annular"`, `"cross"`, `"flat_ribbon"`, `"conical_ribbon"`, `"ringslot"`, `"ringsail"` ([Recovery](physics/recovery.md)) |

A parachute is either a canopy `diameter_m` across, with its type's drag coefficient or your own
`drag_coefficient`, or a [drag area](glossary.md#drag-area) `cd_s_m2`. A drag area is the
parachute's drag coefficient times its area in m², as RocketPy's `cd_s` is.

### Every class and method

| call | what it does |
|---|---|
| `materials()` | the ids of the built-in materials, the ones `material` takes |
| `HprError` | the exception every refusal raises, a `ValueError` |
| `Environment(latitude_deg, longitude_deg, elevation_m, wind_speed_m_s=, wind_from_deg=, gravity=, wind=, temperature_c=, pressure_hpa=)` | the launch site, a wind, the pad's air (the standard atmosphere's unless given), and the gravity model: `"ellipsoidal"` (the default), `"vertical"` or `"vertical_taylor"` (RocketPy's); `wind=` is a wind function, `wind(height_m) -> (east_m_s, north_m_s)` ([Drag and wind of your own](#drag-and-wind-of-your-own)) |
| `DragTable(power_off, power_on=, reference_diameter_m=)`, `DragTable.from_csv(power_off, power_on=, reference_diameter_m=)` | a drag coefficient against Mach number, from `(mach, cd)` rows or CSV files; its `cd0(mach, thrusting=)`, `has_power_on` and `reference_diameter_m` |
| `Motor.from_catalog(name, delay_s=)`, `Motor.from_file(path, delay_s=)`, `Motor.from_eng(text, delay_s=)`, `Motor.from_rse(text, delay_s=)` | a motor; its `designation`, `diameter_m`, `length_m`, `delay_s`, `total_impulse_ns`, `propellant_mass_kg`, `warnings` (the problems found with the motor's file) and `thrust_curve()`, two arrays |
| `Rocket(name, diameter_m)`, `Rocket.from_file(path, configuration=, recovery=)` | a rocket, built or read, with the file's parachutes when `recovery=True`; its `name`, `configuration` and `notes` |
| `add_nose(shape, length_m, material, wall_m=, parameter=, shoulder_length_m=, shoulder_wall_m=, capped_shoulder=, name=)` | the nose: hollow with `wall_m`, solid without; a shoulder, capped or not |
| `add_tube(length_m, wall_m, material, diameter_m=, name=)` | a body tube |
| `add_transition(length_m, aft_diameter_m, wall_m, material, shape=, parameter=, solid=, name=)` | a shoulder or boattail between tubes |
| `add_fins(count, root_chord_m=, tip_chord_m=, span_m=, sweep_m=, thickness_m=, material=, cross_section=, cant_deg=, position=, offset_m=, name=)` | trapezoidal fins |
| `add_motor_tube(length_m, inner_diameter_m, wall_m, material, overhang_m=, position=, offset_m=, name=)` | the motor tube |
| `add_mass(mass_kg, position=, offset_m=, packed_length_m=, packed_diameter_m=, name=)` | a mass, at a point or packed in a cylinder |
| `set_motor(motor)`, `add_parachute(name, ..., released_by=)` | the motor, and a parachute, cut away once parachute `released_by` is fully open |
| `mass_properties(time_s=)`, `static_margin_cal(time_s=, mach=)`, `margin(time_s=, mach=)`, `design_json()` | the mass, center of gravity and inertia; the margin, at Mach 0 unless `mach` is given; the design as JSON |
| `Flight(rocket, environment, rail_length_m, inclination_deg=, heading_deg=, interval_s=, drag_table=, drag=, tip_off=)` | the flight, `drag=` a drag function, `drag(mach, thrusting) -> C_D0` ([Drag and wind of your own](#drag-and-wind-of-your-own)), `tip_off=False` to hold the rocket straight off the rail ([Tip-off](physics/flight.md#tip-off)); its `apogee_m`, `apogee_time_s`, `max_speed_m_s`, `max_mach`, `rail_exit_speed_m_s`, `tip_off_speed_m_s` (with one rail guide left), `landing`, `envelope_flags`, `issue_warnings`, `notes`, `summary`, `events`, `columns` (also as `keys()`), `series`, `flight[name]` and `to_json()` |
| `MonteCarlo(rocket, environment, rail_length_m, runs=, seed=, inclination_deg=, heading_deg=, drag_table=, drag=, tip_off=, mass_sd_fraction=, ...)` | a Monte Carlo run, `tip_off=` as `Flight`'s, the fifteen standard deviations as [Monte Carlo](#monte-carlo) lists them; its `runs`, `seed`, `flown`, `failed`, `failures`, `nominal`, `issue_warnings`, `issue_counts` (how many flights met each), `dispersion`, `columns` (also as `keys()`), `run[name]`, `spread(name)` and `to_csv()` |
| `FlightLog.read(path, mapping=, layout=, sheet=, recording=, fip_header=)`, `FlightLog.header_mapping(path, sheet=)` | a flight log, read by its format's own reader, by a column mapping, by a record layout or, for a Raven FIP export below no header, by a FIP header, each a dict or a JSON file's path ([Reading your own logger](your-own-logger.md#from-python)); `sheet=` picks a workbook's sheet, `recording=` a raw dump's recording, each from 0 ([A file of several records](cli.md#a-file-of-several-records)); its `format`, `logger`, `serial_number`, `firmware`, `flight_number`, `time_s`, `altitude_m`, `channels`, `events`, `stated`, `notes`, `to_dict()`, `smoothed()`, [the smoother](physics/smoother.md)'s track, card and [`issues`](physics/smoother.md#its-warnings), and `readings()`, a dict of the readings `hpr analyze` takes, each within its bound, some with a 90% interval, or withheld ([Flight-log readings](physics/log-readings.md#the-90-intervals)), their known [`issues`](physics/log-readings.md#warnings-that-name-an-issue) and the [`sensor_temperature`](physics/log-readings.md#the-altimeters-own-temperature); and what a table's header states, as a mapping to edit |
| `log.fit(rocket, environment, rail_length_m, inclination_deg=, heading_deg=, tip_off=, height_reads=)` | a least-squares fit of the rocket's simulation to a `FlightLog`, as `hpr fit` runs it: a dict of the `parameters`, each with its `value`, `interval_90` or `no_interval`, what the fit was told (`stated`) and a `caveat` on an interval that fails its test; the `readings` taken from the log, each with its `source` and `provenance`; the `reading_issues` of the log's liftoff and apogee, the fit's own `fit_issues` ([its warnings](physics/flight-fit.md#its-warnings)) and the fitted flight's `issue_warnings`; and `text`, the result as lines to print ([Fitting a simulation to a flight](fitting-a-flight.md#from-python)) |
| `log.ghost(rocket, environment, rail_length_m, inclination_deg=, heading_deg=, tip_off=, height_reads=, pad=, name=)` | the log's path as a `Ghost` for a 3D viewer, with the rocket's simulated flight beside it, marked as simulated; `log.ghost()` is the log alone. Its `to_json()`, `to_czml()` and `to_gltf()` are text to write to a file, `to_dict()` is the same for a program, and `issue_warnings` are the simulated flight's ([Ghost files](format/ghost-files.md#a-simulated-flight-beside-the-log)) |
| `Ghost` | what `log.ghost()` gives: `to_dict()` as a dict, `to_json()`, `to_czml()` and `to_gltf()` as text to write to a file, and `issue_warnings`, the known issues its simulated flight meets |

An argument written `name=` above can be left out, and is given by name. `add_fins`' lengths
have no default, but are named too. Each class and method has a docstring that says what its
arguments mean: `help(hpr.Rocket.add_fins)`, for example. The Rust reference for the package, [`hpr_py`](api/hpr_py/index.html), says how it is
built.

### What is not here yet

The package covers the Rust builder, not the whole library. Not yet:

- An atmosphere written in Python. Rust programs have one today
  ([Models of your own](custom-models.md#an-atmosphere)).
- Staging and mass shifts. A configuration with a stage separation to fly is refused. So is one
  that lights a motor at its stage's separation, as a rocket's JSON or an HPR design can. A
  design of several stages that does fly, flies as one stack, and no stage drops away. A motor
  lit by another's burnout lights on the whole stack. The landing speed and the drift are the
  stack's too. If the real rocket comes apart, one part can land faster and another can drift
  farther. `rocket.notes` says so.
- Swapping a motor into a design read from a file, as `hpr sim --motor` does.
- Separations stored in a design file, as above.
- Monte Carlo's landing ellipses, which `hpr mc` prints and Rust programs get from
  `hpr_analysis`. From Python, NumPy finds them from the run's landing arrays.
- The library's built-in winds that change with height (power law, log law, layers) fly only from
  Rust. A weather file flies from Rust or with
  [`hpr sim --weather`](cli.md#hpr-weather). From Python you can write any of them as a wind function
  ([Drag and wind of your own](#drag-and-wind-of-your-own)).
- Parts from a parts catalog, which only Rust programs build with
  ([Parts from a catalog](the-builder.md#parts-from-a-catalog)).
- Type stubs, so an editor sees the docstrings but not the arguments' types.
- The fit's [Bayesian option](physics/flight-fit.md#the-bayesian-option) and its prediction from
  the boost. `FlightLog.fit` is the least-squares fit.
