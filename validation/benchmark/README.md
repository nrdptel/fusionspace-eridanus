# The open benchmark's files

Public real flights that any rocket simulator can be scored on. The guide, with the scores and how
to enter, is [The open benchmark](https://hpr.fusionspace.co/benchmark.html).

| file | what it holds | written by |
|---|---|---|
| `cases.json` | each flight's design, motor, mass, launch, weather, log and logged apogee, and the rule | `cargo xtask benchmark --cases` |
| `designs/*.ork` | the airframes of the ten flights from RocketPy's examples: no motor, no parachute | the same |
| `weather/*.csv` | the air above each site at the day and hour the flight's example gives, but for Prometheus, whose example reads the air of a year later | the same |
| `predictions/hpr-sim.json` | HPR Sim's apogees, from the committed real-flights report | `cargo xtask benchmark` |
| `checks/hpr-sim-whole-base.json` | HPR Sim's apogees with the whole base's drag kept while the motor burns, as OpenRocket keeps it. It's no simulator's entry: the report uses it to say how much of HPR Sim's score rests on its own rule ([issue #633](https://github.com/nrdptel/fusionspace-eridanus/issues/633)) | `cargo xtask benchmark --cases` |
| `predictions/openrocket.json` | OpenRocket 24.12's | `validation/oracles/openrocket/benchmark.py`, after `cargo xtask benchmark --cases` has written its inputs. That needs RocketPy's files and Macie XL's, fetched under `refs/` |

The scores go to [`validation/reports/benchmark.md`](../reports/benchmark.md) and the JSON beside it.

**Units.** SI throughout: meters, kilograms, seconds, kelvins, pascals, degrees where a name ends
in `_deg`. Heights in a weather table are above sea level. A wind's direction is where it blows
from, clockwise from north. Lengths along a rocket run aft from the nose tip.

**What each field means,** where its name doesn't say:

| field | meaning |
|---|---|
| `design.json` | the same airframe in HPR Sim's JSON. The motor in it can be a stand-in: fly the case's |
| `design.ork_simulation` | for Macie XL, the simulation stored in its `.ork` whose motor and launch are flown |
| `motor.cut_at_s` | the thrust curve stops at this time; nothing is rescaled |
| `motor.reshaped_to` | the curve is stretched to this burn time in seconds, then scaled to this impulse in newton seconds |
| `motor.total_impulse_ns` | the impulse as flown, after the cut or the scaling. A negative thrust in the file reads as zero, which leaves Juno III 2.6 N·s over its 8,800 |
| `mass.without_motor_kg` | the rocket less the motor. Where a team weighed the empty motor with the rocket, it's in here |
| `motor.propellant_mass_kg` | what burns. The motor adds `liftoff_kg` less `without_motor_kg`. Take these over the weights in the thrust file's header, which are often not the flight's |
| `motor.case_diameter_m` | the motor case's diameter as HPR Sim flies it. Only HPR Sim's drag uses it (*What was filled in*, below) |
| `launch.time_utc` | the hour the weather is read at. For Prometheus it isn't the flight's |
| `launch.elevation_m` | the pad above sea level |
| `launch.rail_inclination_deg` | the rail from the horizontal: 90 is upright |
| `launch.rail_heading_deg` | the way the rail leans, clockwise from true north |
| `weather.own_day` | false when the air is another day's |
| `untraced` | inputs a record doesn't settle, beyond those filled in below. `[]` is a flight checked, with nothing else found. `null` is a flight nobody sorted this way |

The wind is steady, with no turbulence. Lengths and heights not in this table are as their names say.
What a case leaves out (how the propellant's balance moves, whether thrust is corrected for the air's
pressure, when a rocket counts as off the rail) is your simulator's to choose. Say so in `how`.

**What was filled in.** RocketPy's examples give a rocket's outside shape, its masses and its drag
curve, and not what a drag model needs besides. So in the ten designs made here:

- every fin is 3 mm (0.12 in) thick, which no source gives;
- the fins' edges are square, but for Juno III's. Its team was cited for truncated-airfoil fins,
  which are modeled here as rounded;
- the rail buttons are all one size, 11.3 mm (0.44 in) across and 8.1 mm (0.32 in) high;
- the finish is a smooth paint's, 20 micrometers, but for Juno III and Cavour, which are
  mirror-smooth. Their examples' drag curves are labeled as RASAero's, whose default finish is that.

Both listed simulators fly the same values.

**The motor case's diameter isn't always the real motor's.** In the ten designs made here it comes
from the size RocketPy's example gives its grains, nozzle or chamber, and in five of them it isn't
the one at the top of the linked thrust file:

| flight | `case_diameter_m`, in mm (in) | thrust file, mm (in) |
|---|---:|---:|
| Prometheus | 128 (5.04) | 98 (3.86) |
| Bella Lui | 88.9 (3.50) | 54 (2.13) |
| Genesis | 84.7 (3.33) | 75 (2.95) |
| Cavour | 67 (2.64) | 75 (2.95) |
| NDRT 2020 | 66 (2.60) | 75 (2.95) |

Astra's match, and the other four thrust files state no diameter. Lince flies 70 mm (2.76 in), and
the bundled ThrustCurve.org record of the M1101 its thrust file is named for says 75 mm (2.95 in).
HPR Sim takes the case's area off its base drag while the motor burns, so a case too wide raises
its apogee and one too narrow lowers it. OpenRocket's drag doesn't use the diameter.

**Reading a weather table.** Heights are geometric. Between two levels the temperature is linear
in geopotential height, and the pressure passes through both levels' values on a curve shaped as dry
air at rest would give. The tables hold no humidity. The wind is taken by its north and east parts.
Four pads (Cavour, Lince, Astra and Andromeda) stand 13 to 37 m (43 to 121 ft) below their table's
lowest level. There the air goes on as the standard atmosphere, 6.5 K warmer for each kilometer
down, from that level's temperature and pressure, and the wind stays that level's.

**Licenses.** Each file in `cases.json` has its own `license` line, with who says so. In short:

- the designs made here and `cases.json` are this repository's, MIT or Apache-2.0, made from inputs in
  RocketPy's examples and, for Macie XL, in its flyer's files (both MIT);
- the weather tables are modified Copernicus Climate Change Service information, CC BY 4.0, and
  each says so in its first lines;
- the logs, and RocketPy's thrust files, are not here. Each is a link at a pinned commit, with its
  SHA-256. Macie XL's two curves are this repository's bundled ThrustCurve.org files.

**Changing a case.** Raise `VERSION` in `crates/hpr-validate/src/benchmark.rs` when a flight, a
logged apogee, an input or the rule changes. Each predictions file then has to be flown again, and
a score on one version doesn't compare with one on another.
