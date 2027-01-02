# `fusionspace.hpr`

FusionSpace HPR · Sim, a flight simulator for hobby and high-power rockets.

Four types make a flight, in the order a program needs them: an ``Environment``, a ``Motor``, a
``Rocket`` and a ``Flight``. A ``MonteCarlo`` run flies one many times, its inputs scattered.
Values are in SI units, named in every argument and attribute. The guide's Python page walks
through them: https://hpr.fusionspace.co/python.html

A ``FlightLog`` is a flight log read into one record, as ``hpr analyze`` reads it. It's read by
its format's own reader, or by the column mapping or record layout you write for your own logger.
``FlightLog.ghost`` lays its path out as a ``Ghost``, for a 3D viewer, with a rocket's simulated
flight beside it.

Import it as ``from fusionspace import hpr``.

## `DragTable`

A zero-lift drag coefficient `C_D0` against Mach number, flown in place of HPR Sim's own drag
(`Flight(..., drag_table=...)`), as RocketPy's `power_off_drag` and `power_on_drag` are.

`DragTable(power_off, power_on=None, *, reference_diameter_m=None)`: each curve is a sequence
of `(mach, cd)` rows with Mach numbers that increase. It can be a list of pairs or a NumPy
array of two columns. The power-on curve is flown while a motor thrusts, and the power-off
curve the rest of the time. With no power-on curve, the power-off curve is flown all of the
time. Between rows the coefficient is interpolated linearly; past the ends it holds the end
values.

The coefficients are on the rocket's reference area, a circle of its largest body diameter.
If `reference_diameter_m` names another, they're rescaled by the ratio of the two areas. Only
the drag is replaced: the normal force, center of pressure and damping stay HPR Sim's.

`DragTable.from_csv(power_off, power_on=None, *, reference_diameter_m=None)` reads each curve
from a CSV file of two columns, Mach number and `C_D0`, under an optional header row, as
RocketPy's drag files are.

### `DragTable.cd0`

`C_D0` at `mach`, from the power-on curve when `thrusting` and the table has one, on the
table's own reference diameter.

### `DragTable.from_csv`

A table read from CSV files: `power_off`'s path, and optionally `power_on`'s.

### `DragTable.has_power_on`

Whether the table has a power-on curve.

### `DragTable.reference_diameter_m`

The diameter the coefficients are on, m; `None` for the rocket's own.

## `Environment`

Where a rocket flies: the launch site, the US Standard Atmosphere 1976, and a wind.

`Environment(latitude_deg, longitude_deg, elevation_m, *, wind_speed_m_s=0.0,
wind_from_deg=0.0, gravity="ellipsoidal", wind=None, temperature_c=None, pressure_hpa=None)`:
a launch site at `latitude_deg` and `longitude_deg`, `elevation_m` above sea level. Longitude
is positive east, so negative in the Americas. A longitude outside -180 to 180 is refused, as
`hpr sim` refuses it. The library would wrap it, so a slip such as `-1069.7` for `-106.97`
would put the site somewhere else.

By default there's no wind. `wind_speed_m_s` makes one blowing **from** `wind_from_deg`,
clockwise from true north, the same at every height. Or give a wind of your own, as a Python
function given as `wind`. It's called as `wind(height_m)`, with a height above sea level in m.
It returns the air's velocity `(east_m_s, north_m_s)`, the way the air moves: a west wind is
`(+speed, 0)`. An exception it raises stops the flight and is raised by `Flight`.

`gravity` says how gravity is found along the flight:

- `"ellipsoidal"`, the default: the full normal gravity vector at the rocket's position.
- `"vertical"`: normal gravity's exact size at the launch site's latitude and the rocket's
  height, along the launch site's vertical.
- `"vertical_taylor"`: RocketPy's formula, a Taylor series in height along the vertical, for
  like-for-like comparisons with RocketPy.

The air is the 1976 standard atmosphere at the site unless `temperature_c` or `pressure_hpa`
gives the pad's, as `hpr sim`'s `--temperature` and `--pressure` do. The standard is then
shifted to pass through them, either one the standard's where it isn't given. On a day warmer
than the standard at the site, the rocket can climb higher than the standard air's apogee.
From a 1,400 m field `hpr sim`'s 54 mm example climbs about 6.5% higher on a 35 °C day. A
temperature outside -90 to 60 °C is refused. So is a pressure more than 15% from the
standard's at the site. Such a pressure may be one reduced to sea level, as a weather report
gives it: give the station's own. The shift holds all the way up, which a real day's warmth
does not. Past 10 km above a warm pad, or 11 km above sea level, the air flown may be denser
than the day's. A flight that climbs there says so in `Flight.notes`.

## `Flight`

A flight: `rocket` launched in `environment` from a rail `rail_length_m` long, flown to the
ground as soon as it is made.

`Flight(rocket, environment, rail_length_m, *, inclination_deg=90.0, heading_deg=0.0,
interval_s=None, drag_table=None, drag=None, tip_off=True)`: the rail is measured from the
rocket's aft end to the rail's top. It leans `inclination_deg` above the horizon (90 is
vertical) toward `heading_deg`, clockwise from true north.

A rocket with two or more rail guides tips off the rail: once the guide ahead of the last has
left, the rocket turns about its last guide until that one leaves too. With `tip_off=False`
the rocket is guided to its last guide and freed with no turn: set it to compare with
OpenRocket or RocketPy 1.13.0, which have no such phase. A rocket with fewer than two guides flies the same both ways.

The flight is recorded every `interval_s` seconds, at least 0.001 s, and at every event. With
no `interval_s`, it's recorded at every step of the integrator. The rocket is copied as the
flight starts, and a flight runs to its end: it can't be interrupted.

A `DragTable` given as `drag_table` is flown in place of HPR Sim's own drag. So is a Python
function given as `drag`, called as `drag(mach, thrusting)` with `thrusting` true while a motor
burns. It returns the rocket's zero-lift drag coefficient `C_D0` on the rocket's reference area.

An exception a function raises stops the flight, whether it's the drag's or the environment's
wind's. It does so even at a trial step the integrator would have retried shorter. `Flight`
raises it unchanged.

Heights are the rocket's center of gravity's, above the launch site. The rocket stands on the
rail at the start, so the first height isn't zero. Speeds are relative to the ground.

A parachute set to open at an altitude above the flight's apogee opens at the apogee. The
flight notes it, as `hpr sim` does, in `notes` and as a `UserWarning`. It notes a fall with no
parachute open the same way: that landing is not a prediction.

### `Flight.apogee_m`

The apogee, m above the launch site; `None` if the flight has none.

### `Flight.apogee_time_s`

The time of the apogee after launch, s.

### `Flight.columns`

The recording's column names, each with its unit: `time_s`, `height_above_ground_m`,
`position_east_m`, `airspeed_m_s`, `mach`, `thrust_n`, `mass_kg` and the rest.

### `Flight.envelope_flags`

Where the flight's numbers deserve less trust. An empty list for a flight that raises none.
Each is a dictionary of:

- `flag`: `"unstable_under_power"`, `"unstable_without_margin"`,
  `"beyond_validated_range"`, `"high_angle_of_attack"`, `"outside_core_band"` or
  `"beyond_envelope"`.
- `low_end`, the low end of the margin in `value`. It's for `"unstable_under_power"` on a rocket
  with one fin set behind another, where `value` reads high: read it first. `None` for the rest.
- `value`, the peak that raised it. It's a stability margin in calibers, a pitch-moment slope
  per radian, a Mach number or an angle of attack in radians.
- `time_s` and `height_above_ground_m`, the peak's.
- `message`, saying what it means.

### `Flight.events`

The flight's events in order, each a dictionary of:

- `kind`: `"liftoff"`, `"rail_exit"`, `"burnout"`, `"apogee"`, `"deployment"`,
  `"ground_hit"` and others.
- `index`, of the device or motor it is about; `None` for none.
- `time_s`, after launch.
- `sample`, the flight's state then, as `hpr_sim::Sample` writes it in JSON. Its `cg_enu_m`
  is the center of gravity east, north and up of the pad, m.

### `Flight.issue_warnings`

The known errors in HPR Sim's drag, stability or flight path this flight meets. An empty
list for a flight that meets none. Each is a dictionary of:

- `issue`, its number on GitHub.
- `kind`: `"drag"`, `"stability"` or `"flight"`.
- `url`.
- `max_mach`, the flight's top Mach number, with its `time_s`.
- `parts`, the ids of the parts whose shape meets the issue's condition.
- `message`, saying which way its numbers lean.

The drag issues are 18, 67, 68, 69, 70, 72, 73, 228, 667, 858, 870, 1513, 1514, 1572
and 1984. Issues 179 and 354 are a separated part's drag. The descent's, 741, 756, 1038,
1165 and 2133, are of kind drag too. The stability issues are 64, 87, 120, 121, 172, 325,
326, 672, 679, 680, 681, 730, 1020, 1198, 1290, 1777, 2127, 2139, 2140 and 2169. The flight issues
are 8, 106, 213, 219,
1424 and 1432, on the flight's path, whose signs depend on the case, and 1019, on the top
Mach number. Issues 666 and 673, a dropped part's flight and a pushed piece's path, are of
kind flight too. So are 1264, a streamer past its fit or a motor's curve flown as measured,
and 2073. Issue 2073 says the rail-exit speed reads high where a stand in thinner air than
sea level's measured the curve. Issue 1201 is of kind flight too, a rail-exit speed that
reads high because the design has no rail button or launch lug. Issues 670, 1236 and
1538 are of kind flight too, on its path. They are a sustainer unstable after the split, a
motor lit after the apogee, and a steep angle just off the rail. Issues 595 and 890, the
weather's, are of kind flight too: air from a profile with no humidity, and a wind from a
table. A flight flown here meets neither: it flies no weather profile or wind table, and a
wind given as a function is no table. Issues 1033 and 1348 are of kind flight too: the roll
damping that canted fins spin against. So is 1521, the Earth's rate left out of the turning.
So are 2137, the pitch damping, and 2134 and 2135, a built rocket's center of gravity off
its axis and a tilted rail's guide play. So is 2124, a motor lit falling with no apogee before
it.

Some messages name another issue on the same condition. Issue 18's names 585 and 782, 68's
names 635, 709 and 1812, and 69's names 484. Issue 67's names 1828, 70's names 1826, 72's
names 1827, and 1201's names 2114. Issue 228's names 767, and 679's names 228, 234 and 767. Issue 858's
names 614. Issue 1198's names 618, 619, 710 and 1346. Issue 219's
names 668, 1513's names 678, and 1514's names 622. Issue 1033's
names 2138, 1348's names 2080, 1424's names 2078, and 2137's names 2136 past Mach 1.

`parts` is empty for what every rocket has: base drag (68 and 667), friction (18) and the
whole drag faster than sound (1513). It's empty for 8, 121, 172, 179, 219, 354, 595, 666,
670, 672, 673, 890, 1019, 1198, 1201, 1290, 1521, 1538, 2134, 2135, 2137 and 2169 too. So is it
for the descent's and the motor's: 741, 756, 1038, 1165, 2133, 1264 and 2073. For 1236 and
2124 it names the mounts of the motors lit late. For 1033 and 1348 it names the canted fin
sets, for 2127 the flare, and for 2139 and 2140 the nose.

### `Flight.keys`

The recording's column names, as `columns`: with `flight[name]`, a flight reads as a
dictionary of arrays.

### `Flight.landing`

Where and how it landed, as a dictionary; `None` if it didn't land. The dictionary holds
`time_s`, `latitude_deg`, `longitude_deg`, `east_m` and `north_m` of the pad, `distance_m`,
`ground_hit_speed_m_s` and `descent_rate_m_s`. Its `body` is the separated body it is
about: `None`, the rocket itself, for a flight with no separation. Under a parachute the time,
the drift and the speeds rest on one drag coefficient at every speed. That can read the drift
short, or on short lines the landing speed low (issue 741). Of a rocket that falls with no
parachute open these are not a prediction: `notes` says so.

### `Flight.max_mach`

The top Mach number.

### `Flight.max_speed_m_s`

The top speed, m/s.

### `Flight.notes`

What the flight's own numbers add, one line each. `Flight` raises each as a `UserWarning`
too, and an empty list means none holds:

- The rocket fell from its apogee with no parachute open, to the ground or for more than
  1 s. Its landing is then not a prediction.
- A parachute set to open at an altitude above the apogee opened at the apogee.
- A flight from a warm pad climbs higher than any sounding backs its air.

### `Flight.rail_exit_speed_m_s`

The speed as the last rail guide left the rail, m/s, or the aft end with no guides.

### `Flight.series`

The recording, one NumPy array per column, by name.

### `Flight.summary`

Every metric of the flight, as a dictionary: apogee, peaks, stability margins and
landings, as `hpr_sim::metrics::FlightSummary` writes them in JSON.

### `Flight.tip_off_speed_m_s`

The speed as the guide ahead of the last one left the rail, m/s: with one guide left the
rocket is first free to turn. IREC's minimum speed counts that instant, and so does EuRoC's with
two guides; with more, EuRoC's can come earlier, and this speed then reads high for it.
`None` with fewer than two guides at different stations, with tip-off turned off, and for a
rocket that never got that far.

### `Flight.to_json`

The flight as JSON text, as the Rust `hpr::Flight` writes it: its result, its summary and
its issue warnings (`issue_warnings`). The result holds its events, how it ended and the
integrator's work.

## `FlightLog`

A flight log read into one record, as ``hpr analyze --record`` prints it. It holds a clock,
every channel the logger recorded on it, and what the file states about itself. The channels
are in SI units, degrees for angles. Read one with ``FlightLog.read``.

### `FlightLog.altitude_m`

The primary track, the barometric altitude above the logger's zero (for a mapped table,
the pad), m, on ``time_s``; NaN at a gap.

### `FlightLog.channels`

Every column the file holds, in its order, the primary track's among them. Each is a dict
of:

- ``column``, its name.
- ``quantity``, what it measures.
- ``unit``.
- ``time_s`` and ``values``, NumPy arrays, NaN at a gap.

### `FlightLog.events`

What the logger says happened and when: each a dict of its ``time_s`` and ``name``.

### `FlightLog.firmware`

The logger's firmware version, as the file states it, or ``None``.

### `FlightLog.fit`

Fits ``rocket``'s simulation to this log by least squares, as ``hpr fit`` does, and gives
the fit as a dict. The simulation's drag, its motor's impulse and burn time, a constant
wind and the structure's mass are moved until its flight, read as the log's sensor reads
it, passes through the log's heights from a second before liftoff to apogee. A log with
latitude and longitude is fitted through its drift too.

``fit(rocket, environment, rail_length_m, *, inclination_deg=90.0, heading_deg=0.0,
tip_off=True, height_reads=None)``: the launch is given as ``Flight`` takes it. The
environment's air is flown as given: give it the day's temperature, as the intervals were
tested on fits told it. On a day warmer than the air flown the impulse scale fitted to a
barometer's heights reads low, and so does the drag scale fitted to height climbed; on a colder
one both read high. Their intervals don't allow for it.
The environment's wind, averaged over the climb, is what the fit is
told of the wind before the log. A log with no latitude and longitude can't tell the wind,
so on one the fit is told a wind of at least 5.16 m/s, the wind its intervals were sized
in: a slower wind is raised to that along its own direction, and calm air to that toward
the east. ``height_reads`` is ``"barometer"`` or ``"height_climbed"``; with ``None`` the
log's main altitude is taken as a barometer's.

``parameters`` lists six dicts, in the fit's order: ``drag_scale``, ``impulse_scale``,
``burn_time_scale``, ``wind_east_m_s``, ``wind_north_m_s`` and ``mass_scale``, named by
``parameter``. Each holds its ``value``, a factor or for the wind a speed in m/s, its
``standard_error``, and what the fit was told of it, ``stated`` (``mean`` and ``sd``).
``interval_90`` is its least-squares 90% interval, ``low`` and ``high``, or ``None`` with
``no_interval`` saying why: ``"not_asked"`` for the burn time's scale,
``"height_alone"`` for the wind on a log with no latitude and longitude, and
``"no_standard_error"`` where its standard error sizes none.

``tested_range`` is the range the intervals were tested over, ``low`` and ``high``: what
the synthetic flights drew that parameter's true value from, and for a wind component the
fastest wind drawn, either way. ``outside_tested_range`` says the fitted value lies
outside it, or for the wind that the fitted wind is faster. No test covers the fit's
intervals out there, and ``text`` marks the value with a ``†``.

``caveat`` is ``None`` for an interval that passes its test on the synthetic flights. The
drag scale's and the wind toward the east's don't: ``below`` of ``flights`` truths lay
below each where ``meant`` are meant. Its ``message`` says which way that errs. The fitted
drag may read high, and a flight predicted from it low. The real wind may be further
toward the west.

``readings`` says what was read from the log and where each came from: ``liftoff`` (or
``None`` for a log that starts in flight), ``apogee``, ``height_track`` and
``horizontal_track`` (or ``None``). Each gives its ``source`` and its ``provenance``,
measured or derived. The tracks give their quarter-second ``bins`` and ``bins_read``.

``wind_past_scan`` is ``None`` unless the fit left a second answer in the wind, which it
can on a log with latitude and longitude. The fit scans the wind to 12 m/s and searches
again from the scan's lows, and a search that ends past 12 m/s isn't taken. Where one
ended there and fits the log better than the fitted wind, this is a dict of its wind
(``wind_east_m_s``, ``wind_north_m_s``, ``speed_m_s``, ``from_deg``), its misfit
``chi2``, the fitted answer's ``standing_chi2``, which is higher, and a ``message``. The
fit can't tell which of the two is the flight's wind: take the fitted wind and the scales
fitted with it as unsettled, and if the day's wind was near the second answer, fit again
from an ``Environment`` with that wind.

``issue_warnings`` lists the known issues the flight at the fitted parameters meets, as
``Flight.issue_warnings`` gives them: where HPR Sim's drag or stability is known to read
wrong on this flight, the fitted scales take that error in.

``envelope_flags`` lists where that flight deserves less trust, as ``Flight.envelope_flags``
gives it. Of a flight unstable under power, neither the fitted apogee nor the scales are a
prediction.

``fit_issues`` lists the known issues the fit itself meets, as ``hpr fit`` warns of them.
Each says where a fitted value or its interval is known to lean, or isn't checked. It is
a dict of its ``issue`` number, its ``message`` and its ``url``. ``noise_from_another`` says the fit
kept another answer than the one its noise was taken from, which one of them warns of.

``reading_issues`` lists the known issues the log's liftoff and apogee meet. The fit's
window starts and ends by those two readings. Each is a dict as ``FlightLog.readings``
gives it: its ``issue`` number, ``message``, ``url`` and the readings it ``bears_on``.
``beyond_tables`` lists where the fitted flight went past an end of the environment's
wind or air table.

The dict also holds ``height_read_as``, in ``height_reads``' two words, the residual's
``rms_m`` and ``misfit_share``, ``converged``, ``clock_offset_s``, ``height_offset_m``,
``flights_flown``, ``stated_apogee_m``, ``fitted_apogee_m``, ``fitted_apogee_time_s``
(seconds after ignition) and ``fitted_max_mach``. The two apogees are the climb's as the
fit flies it, with no recovery device opening. ``text`` is the whole fit as lines of text
to print.

The intervals were tested on synthetic flights only. A scale is the factor that best fits
this one flight, not the rocket's drag at every speed.

Raises ``HprError`` for a log with no apogee or too little of its climb, a flight that
separates, a launch that can't be flown, and a log no flight of the design passes through.

### `FlightLog.flight_number`

The flight's number in the logger's memory, as the file states it, or ``None``.

### `FlightLog.format`

The file format it was read as, such as ``"generic_table"`` for a table read by a mapping.

### `FlightLog.ghost`

The log's path as a ghost file holds it, for a viewer or a program: a ``Ghost``, as
``hpr analyze --ghost`` writes it. Its clock counts from the log's liftoff, and its frame is
at the pad. The guide's page on ghost files says what each number is and what is assumed
where the log can't say.

With a ``rocket``, its simulated flight goes in as one more track, marked as simulated. The
rocket is flown in ``environment`` off a rail of ``rail_length_m``, as ``Flight`` flies it.
The known issues that flight meets are in ``Ghost.issue_warnings``. Its clock is lined up
with the log's at liftoff. Its height is read as the log's sensor reads it: ``height_reads``
is ``"barometer"`` or ``"height_climbed"``, and with ``None`` a log's main altitude is taken
as a barometer's. It holds which way the rocket points until it comes down under a parachute
or streamer, or tumbling.

``pad`` is the pad's latitude and longitude in degrees, and its height above the WGS 84
ellipsoid in m if known, as ``(39.39, -8.29)`` or ``(39.39, -8.29, 120.0)``. Without it the
place comes from the log's GNSS fixes, or, where it has none, from the ``environment``'s
site. The simulated flight is laid from the pad wherever its environment is.

``name`` is what to call the log's track. The simulated one takes the rocket's name.

The simulated track is HPR Sim's model of the flight, not a measurement.

Raises ``HprError`` for a log with no height and no track, and for a rocket given without an
environment and a rail, or an option of the launch without a rocket. It raises it too for a
launch that can't be flown or never leaves the pad, and for a rocket unstable under power,
whose path is no prediction to draw.

### `FlightLog.header_mapping`

What the header of the table at ``path`` states, as a column mapping: a dict to edit and
give back to ``FlightLog.read`` as ``mapping``. Set each column's ``quantity`` and
``unit``. Set ``primary`` to the column, from 0, that is the barometric altitude above the
pad. ``sheet`` names a sheet of a workbook (``.xlsx`` or ``.xls``), from 0.

### `FlightLog.logger`

The logger, as the file names it; ``"unknown"`` for one read by a mapping or a layout.

### `FlightLog.notes`

What the reader noticed and worked around, such as a column kept as written.

### `FlightLog.read`

Reads the flight log at ``path``. It's read by its format's own reader, or by one of:

- ``mapping``, a column mapping, for a table.
- ``layout``, a record layout, for binary records or a serial console's capture of them.

A mapping or a layout is a dict, or the path of its JSON file. The schemas
``schema/cli/analyze-mapping.schema.json`` and ``analyze-layout.schema.json`` describe
them. ``FlightLog.header_mapping`` gives the mapping a table's header states.

``sheet`` names a sheet of a workbook (``.xlsx`` or ``.xls``), from 0. The sheet is read by
its format's own reader, a mapping or a FIP header. With no ``sheet``, it's the
workbook's one sheet that reads as a log. ``recording`` names an Entacore AIM raw dump's
recording, from 0.

``fip_header`` reads a Featherweight Raven's FIP export that lost its header line. The
export is read under the header ``fip_header`` states, a dict or a JSON file's path
(``schema/cli/analyze-fip-header.schema.json``).

Raises ``HprError`` naming the field a mapping, layout or header fails, the choice a file
of several records needs, or why the log doesn't read.

### `FlightLog.readings`

The readings taken from the log on its own, as ``hpr analyze`` takes them, as a dict. It
holds ``liftoff``, ``apogee``, ``max_speed``, ``max_acceleration``, ``burnout``,
``landing``, ``flight_time``, ``drogue_descent`` and ``main_descent``. Each has one of:

- ``status`` ``"read"``, with its value and the bound its error stays within. It gives the
  track it came from (``source``), whether it was measured, derived or clipped
  (``provenance``), and how it was read (``method``).
- ``status`` ``"withheld"``, with a ``reason`` and its ``detail``.

The keys of a value and its bound name their unit. ``liftoff``, ``burnout``, ``landing`` and
``flight_time`` hold ``time_s`` and ``bound_s``. ``apogee`` holds ``height_m`` above the
pad and ``altitude_m`` above the track's own zero, with ``bound_m``, ``time_s`` and
``time_bound_s``. On a short pad, a log that holds little or none of the pad, ``height_m``
is above the track's zero too. An RRC3's file has its zero in the climb, and its pad is
placed below that. ``max_speed`` holds ``speed_m_s`` and ``bound_m_s``, and
``max_acceleration`` holds ``acceleration_m_s2`` and ``bound_m_s2``. Each descent holds
``rate_m_s`` and ``bound_m_s``, and ``landing`` the mean rate from apogee,
``mean_descent_rate_m_s`` and ``mean_descent_rate_bound_m_s``.

Twelve readings state a 90% interval, ``low`` and ``high``: ``liftoff``, ``burnout``,
``landing``, ``flight_time`` and the main's ``opening`` as ``interval_s``, ``max_speed`` and
each descent as ``interval_m_s``, ``max_acceleration`` as ``interval_m_s2``, ``landing``'s
mean rate as ``mean_descent_rate_interval_m_s``, and ``apogee``'s height and time as
``height_interval_m`` and ``time_interval_s``. On a floor the apogee's, the top speed's, the
burnout's and the top acceleration's are ``None``; a burnout floor then states ``lower_end_s``, and a clipped
top acceleration ``lower_end_m_s2``.

An apogee, a top speed, a burnout and a top acceleration each say whether it's a floor
(``is_floor``). A floor's true value is at least the value less its bound, and may be higher by any amount.
A top acceleration is one too where the accelerometer took less than about 100 samples a second
over the burn, ``burn_interval_s`` past 0.0105. A motor's peak can lie between two such samples.
So is one whose thrust the accelerometer holds only in part (``thrust_in_part``).
A top acceleration also says why it is clipped (``clip``): ``"range"``, ``"flat"`` or
``None``.

Beside the readings, the dict says how they were taken: the track's ``source``,
``sample_interval_s`` and ``step_m``, and the running median's ``median_window_s`` and
``peak_bound_m``. It gives ``pad_altitude_m`` too, with ``pad_bound_m``, how far the pad may
be from it, which is in the bounds already; and the axial ``accelerometer`` the top
acceleration and burnout came from, or ``None``. ``pad_placed_within_m`` is the same distance, in
meters, where the format's rule places the pad, as it does most RRC3s'; else it is ``None``.

``day_air`` compares the log's temperature at the pad with the standard atmosphere's at the
pad's height above sea level, or is ``None`` where the log has no temperature, no such
height, a temperature outside −100 to 100 °C, a column of one value at a unit's zero (0 K,
0 °C or 0 °F: no sensor), or the pad isn't found. ``offset_k`` is the difference,
``covered`` whether the bounds' 15 K allowance covers it, and ``share`` how much the day's
air may move a barometric height, speed or rate.

``issues`` lists the known issues the readings meet, as ``hpr analyze`` warns of them.
Each says where a reading off the height track or the accelerometer, its bound or its 90%
interval is known to lean, or isn't checked. Each is a dict of its ``issue`` number, its
``message``, its ``url`` and ``bears_on``. ``bears_on`` names the readings it bears on,
such as ``"apogee_height"``, ``"top_speed"`` or ``"burnout"``. A log with no reading off
its height track or its accelerometer lists none. ``pad_s`` is how long the log
holds before liftoff's earliest time, in seconds, or ``None`` where no liftoff is read,
and ``log_format`` the format it was read as.

``sensor_temperature`` is the altimeter's own temperature from the pad to apogee, or
``None`` where the log has none or no apogee. ``largest_move_k`` is the furthest it moved
from ``pad_k`` and ``fastest_rate_k_per_s`` the fastest it changed. ``past_the_lines``
says one of them passed 3 K or 1 K/s. Those are the lines at which the research note
behind leaving the sensor's temperature out of the apogee asks for a note. Its ``note``
then names the change in a sentence, and is ``None`` otherwise.

### `FlightLog.serial_number`

The logger's serial number, as the file states it, or ``None``.

### `FlightLog.smoothed`

The flight smoothed over every sensor, as ``hpr analyze`` smooths it, as a dict. Its
``status`` is ``"read"`` or ``"withheld"``; a log not smoothed holds a ``reason`` and its
``detail``.

A log smoothed holds a track, one entry for every sample of every sensor: ``time_s`` on the
log's clock, ``height_m``, ``height_sd_m``, ``speed_m_s`` and ``speed_sd_m_s``, a value and
its standard error, its 90% interval ± 1.645 of them. It holds ``liftoff`` and
``apogee_time_s``. ``health`` is the health card's figures and ``card`` the same as text.
``health["assumed_pad"]`` says the log held too little of the pad, as one written from
launch does, and the track then stands on the logger's zero.
``health["apogee_past_reading_bound"]`` says the smoothed apogee passes the reading's bound:
go by the reading. ``apogee_is_floor`` says the log ends on the climb, so the rocket may have
gone higher.

``issues`` lists the known issues the track meets. Each says where a smoothed height, a
smoothed speed or one of their intervals is known to lean, or isn't checked. Each is a
dict of its ``issue`` number, its ``message`` and its ``url``. Its ``bears_on_height`` and
``bears_on_speed`` say whether it bears on the heights, the speeds or both. No real
flight has checked the intervals, so every track lists that one.

### `FlightLog.stated`

What the file states about the flight, such as the logger's own apogee, as a dict.

### `FlightLog.time_s`

The primary track's times, s, from the logger's zero, increasing. Empty for a log with no
primary track, such as a table read by a mapping that marks none.

### `FlightLog.to_dict`

The whole record as a dict of lists, gaps as ``None``: the document ``hpr analyze
--record`` prints, without its ``tool``.

## `Ghost`

A flight's path as a ghost file holds it, from ``FlightLog.ghost``. It holds the log's track, on
a clock from its liftoff and in a frame at the pad. With a rocket, it holds its simulated
flight's track beside it. Write ``to_json()``, ``to_czml()`` or ``to_gltf()`` to a file for a
viewer, or take ``to_dict()`` for a program.

### `Ghost.issue_warnings`

The known issues the simulated flight meets, as ``Flight.issue_warnings`` gives them. Each
says where HPR Sim's drag, stability or flight path is known to read wrong on a flight like
it. Empty for a log alone.

### `Ghost.to_czml`

The ghost as CZML text, for Cesium.

### `Ghost.to_dict`

The ghost as a dict: its ``pad`` and its ``tracks``, as the JSON file holds them. A track's
``simulated`` is ``None`` for a log's. For a simulated flight's it is a dict. It says what
flew, how its clock was lined up (``clock_from``, ``clock_bound_s``) and each thing
``assumed``. Its ``cautions`` say where the flight left the range HPR Sim's models hold in.

### `Ghost.to_gltf`

The ghost as glTF text, for a 3D tool: one file with its numbers inside.

### `Ghost.to_json`

The ghost as JSON text, by the schema ``hpr analyze --ghost`` writes.

## `HprError`

An error from FusionSpace HPR. It's an input out of its domain, a part out of order, a motor or material that isn't there, or a flight that failed. The message is the library's.

## `MonteCarlo`

A Monte Carlo run, flown as soon as it is made: `rocket` flown `runs` times from the same rail
in `environment`. Each flight's inputs are drawn at random about the nominal flight's.

`MonteCarlo(rocket, environment, rail_length_m, *, runs=100, seed=0, inclination_deg=90.0,
heading_deg=0.0, drag_table=None, drag=None, tip_off=True, mass_sd_fraction=0.0, cg_sd_m=0.0,
drag_sd_fraction=0.0, impulse_sd_fraction=0.0, burn_time_sd_fraction=0.0, delay_sd_s=0.0,
wind_sd_fraction=0.0, wind_from_sd_deg=0.0, inclination_sd_deg=0.0, heading_sd_deg=0.0,
deployment_lag_sd_s=0.0, cg_lateral_sd_m=0.0, thrust_tilt_sd_deg=0.0, thrust_offset_sd_m=0.0,
fin_angle_sd_deg=0.0)`: the rocket, the environment and the rail as `Flight` takes them.
The keyword arguments after `tip_off` are standard deviations, one for each input the run
scatters, each 0 (not scattered) unless given. They're `hpr mc`'s options, with the same names
as its JSON output:

- each stage's mass without motors, and each motor's impulse and burn time, as fractions of
  their nominal values (0.02 is 2%).
- the rocket's drag coefficient and the wind's speed, also as fractions.
- each stage's center of mass, m.
- each motor's ejection delay and each parachute's lag after its trigger, s.
- the wind's direction and the rail's angle and heading, degrees.
- each stage's center of mass off the axis and each motor's thrust line at its nozzle, m, and
  each motor's thrust angle to the axis, degrees. Each is one direction's: two are drawn, across
  the axis at right angles.
- each flat fin's angle to the airframe, degrees, about its set's cant. A pod's fins and tube
  fins take none.

Each input is drawn from a normal distribution about its nominal value, independently. The
guide's Monte Carlo page says what each does and where to find numbers for them. A
`UserWarning` is issued for each one given that the run knows changes no flight:
`wind_sd_fraction` or `wind_from_sd_deg` when the environment's wind is calm at every height (a
wind function is never taken as calm), `delay_sd_s` when no recovery device or separation
fires on a motor's timed ejection delay, `deployment_lag_sd_s` when no recovery device deploys,
and `fin_angle_sd_deg` when the airframe has no flat fins. The warnings come once the run has
flown.

The run is the Rust library's `MonteCarlo::run`, its flights spread over threads of its own. There
are as many as the machine runs at once, unless `RAYON_NUM_THREADS` says otherwise. Ctrl-C stops
a run made on Python's main thread, once the flights being computed have finished. It raises
`KeyboardInterrupt`, with no results. A flight's draws depend only on the seed, its index and the
inputs. So the same seed, rocket and options fly the same flights, bit for bit, on one platform,
on any number of threads. `hpr mc` built the same way (both release builds) flies them too.

A flight that fails is counted (`failed`, `failures`) and kept in the table, never dropped. It
fails when its draw is impossible (such as a negative mass) or its flight stops with an error.

The run reads as a dictionary of NumPy arrays: `run["apogee_m"]`. Each array is a column of
`hpr mc --export`'s table, one value per flight in index order. `columns` lists them: what each
flight drew and what it came to. A number is a `float64` array, NaN where a flight has none (a
failed flight, or a peak its flight didn't reach). `index` is a `uint64` array. `outcome`,
`failed_at`, `reason`, `termination`, `margin_low_end` and `flags` are arrays of strings, empty
where a flight has none. A failed flight's `flags` is empty too, since what it would have raised isn't known.
Leave out the flights whose `outcome` is `failed` before taking a share of `flags`, or count
each as raising it for the most the share could be.

A drag function or a wind function is called from the run's threads, one call at a time. An
exception one raises stops the flights still to fly, and is raised here. The calls come in no
set order, so a run repeats bit for bit only with a function whose answer depends on its
arguments alone.

### `MonteCarlo.columns`

The table's column names, in `hpr mc --export`'s order. First come `index`, `outcome`,
`failed_at` and `reason`. Then come what each flight drew, such as `drag_scale`,
`stage_1_dry_mass_scale` and `motor_1_impulse_scale`. Last comes what it came to, such as
`apogee_m`, `landing_distance_m` and `flags`.

### `MonteCarlo.dispersion`

Each standard deviation the run was given, by its argument's name, 0 for one not
scattered.

### `MonteCarlo.failed`

How many flights failed.

### `MonteCarlo.failures`

The failed flights, grouped by where they failed and why, as `hpr mc`'s JSON lists them.
Each group is one dictionary, of:

- `at`: `"inputs"`, making the flight's inputs from its draw, or `"flight"`, flying them.
- `reason`, the first such flight's error, and `count`. Flights whose errors differ only in
  a value they state, such as the mass each drew, are in one group.
- `up_to`, the most of all the flights the same scatter could give that may fail so, at
  95% confidence (the one-sided Clopper–Pearson upper bound on `count` of the flights).
- `first_index`, the first such flight's row in the table.

### `MonteCarlo.flown`

How many flights ran without an error: `runs` less `failed`. One that never left the rail
is among them: its `termination` is `no_liftoff` or `stalled_on_rail`, and it has no apogee.

### `MonteCarlo.issue_counts`

The known issues the nominal flight or any scattered flight meets, as `hpr mc` warns of
them. The nominal flight's come first, then the rest by the first flight that meets each.
Each is a dictionary as `Flight.issue_warnings` gives it. Its figures are the nominal
flight's, or flight `first_flight`'s where the nominal one doesn't meet it. Five more keys
say how often it is met:

- `nominal`, whether the nominal flight meets it.
- `flights`, how many scattered flights that flew to the ground meet it.
- `failed`, how many failed, or couldn't be asked for their issues: each may have met it.
- `up_to`, the largest share of the flights this scatter could give that may meet it, at 95%
  confidence. It is the one-sided Clopper–Pearson upper bound on `flights` and `failed` together.
- `first_flight`, the row in the table of the first scattered flight that meets it, or `None`
  where none does.

Issue 1264 can be here twice, for a streamer past its drag's fit and for a motor's curve
flown as measured, each counted on its own.

### `MonteCarlo.issue_warnings`

The known issues the nominal flight meets, each a dictionary as `Flight.issue_warnings`
gives it, and an empty list for a flight that meets none. A scattered flight can meet others,
as one that passes a speed the nominal flight stays under does: `issue_counts` has them all.

### `MonteCarlo.keys`

The column names, as `columns`: with `run[name]`, a run reads as a dictionary of arrays.

### `MonteCarlo.nominal`

The nominal flight's summary, every input at its nominal value, as `Flight.summary` gives
it.

### `MonteCarlo.runs`

How many flights the run flew, failed ones included.

### `MonteCarlo.seed`

The run's seed.

### `MonteCarlo.spread`

How a number column spreads over the run, as `hpr mc --json` gives the apogee's and the
landing distance's: a dictionary of `attempted` (the flights tried), `count` (those with
a value), `mean`, `standard_deviation` (`n - 1`), `min`, `p05`, `p50`, `p95` and `max`,
over the flights with a value; each `None` when too few flights have one.
`missing_up_to` is the most of all the flights the same scatter could give that may have no
value, at 95% confidence (the one-sided Clopper–Pearson upper bound).

A failed flight, or one without the figure, is left out of those but not forgotten.
`p05_counting_missing` and `p95_counting_missing` are the 5th and 95th percentiles of
every flight tried, each flight with no value placed past that end: the worst case the
missing flights allow. They are `-inf` and `inf` when too many have no value for the rest
to bound them, and `None` when every flight has one. NumPy's `nanpercentile` drops the
missing flights instead, so it reads each tail short if they would have fallen beyond it.

`upper_95_95` is Wilks's one-sided 95/95 upper tolerance bound: at 95% confidence, at least
95% of the flights this scatter could give lie at or below it. It is one of the run's largest
values, the largest at 59 to 92 flights and the second largest at 93 to 123. A flight with
no value counts as above it, so it is `inf` when too many have none, and `None` under 59
flights, the fewest that give the bound. `lower_95_95` is the same on the low side, the bound
for a stability margin. There a flight with no value counts as below it, so it is `-inf` when
too many have none.

### `MonteCarlo.to_csv`

The table as CSV text, the bytes `hpr mc --export` writes for the same run. A header gives
the columns in words, with their units in brackets: `apogee [m]` for `run["apogee_m"]`.
Then comes one line per flight. Each number is in the shortest form that reads back to the
same bits, and a missing one is an empty cell.

The bytes match for a rocket read with `Rocket.from_file(..., recovery=True)`. `hpr mc`
flies the file's recovery devices, and a rocket read without `recovery=True` flies none of
them. Its table then has no column for their deployment lags, and its landings differ.

## `Motor`

A solid rocket motor: its thrust curve, masses and size, and its ejection delay.

### `Motor.delay_s`

The ejection delay, s, where the motor has a delay in seconds; `None` for none, or a
plugged motor.

### `Motor.designation`

The designation, such as `"H54"`.

### `Motor.diameter_m`

The case diameter, m.

### `Motor.from_catalog`

The motor in HPR Sim's built-in catalog whose designation or common name is `name`
(`"H54"`, `"168H54-10A"`), ignoring case, spaces and hyphens. Between two digits, a space or
hyphen counts, so `"G12-5"`, a G12 with a delay after it, is refused with the motors it
could mean. The motor comes with its default
thrust curve, a bundled file within 1% of ThrustCurve.org's stated figures where it has
one. A failing file still flies, and each of its warnings is raised as a `UserWarning` and
kept in `warnings`. `delay_s` sets its ejection delay; the designation's own delay is not
used. The command `hpr motors list` lists the catalog's motors.

### `Motor.from_eng`

The one motor in a RASP `.eng` file's text. What the reader warned of, such as a curve that
doesn't end at zero thrust, is raised as a `UserWarning` and kept in `warnings`.

### `Motor.from_file`

The one motor in a `.eng` or `.rse` file, by its extension, its warnings raised as
`from_eng`'s are.

### `Motor.from_rse`

The one motor in a RockSim `.rse` file's text, its warnings raised as `from_eng`'s are.

### `Motor.length_m`

The case length, m.

### `Motor.propellant_mass_kg`

The propellant's mass at ignition, kg.

### `Motor.thrust_curve`

The thrust curve's points: two NumPy arrays, the times after ignition, s, and the
thrusts, N.

### `Motor.total_impulse_ns`

The total impulse, N·s.

### `Motor.warnings`

What building the motor warned of: for a catalog motor, its default curve file more than
1% from ThrustCurve.org's figures, a propellant mass more than 5% below the record's, a
loaded mass more than 5% from the record's, a burnout mass more than 5% from the record's
burnout mass, or a propellant share outside the records' span. For a motor from a file, what
its reader warned of, each naming its line.

## `Rocket`

A rocket: built part by part from the nose back, or read from a design file.

`Rocket(name, diameter_m)`: a rocket called `name`, `diameter_m` across outside, its first
tube's diameter and its nose's.

Parts go on in order: the nose, then tubes and transitions; fins, a motor tube and masses go
on or in the tube before them. Every part names its material by a built-in id
(`hpr.materials()`). Each method returns the rocket, so calls can be chained.

### `Rocket.add_fins`

Adds `count` trapezoidal fins `thickness_m` thick to the tube before them. Their shape is a
root chord, tip chord and span, and the sweep: how far aft of the root's leading edge the
tip's is.
Every argument after `count` is keyword-only, so a swap of two lengths shows in the call.
`cross_section` is `"square"`, the default, `"rounded"` or `"airfoil"`. They sit flush
with the tube's aft end unless `position` (`"top"`, `"middle"`, `"bottom"` or `"after"`)
and `offset_m`, aft of it, place them.

### `Rocket.add_mass`

Adds a mass of `mass_kg` in the tube before it: a point, or packed in a cylinder
`packed_length_m` long and `packed_diameter_m` across. It's placed by `position` (`"top"`,
the default, `"middle"`, `"bottom"` or `"after"`) and `offset_m` aft of there.

### `Rocket.add_motor_tube`

Adds a motor tube `length_m` long, with an `inner_diameter_m` bore and a wall `wall_m`
thick, in the tube before it. It sits flush with that tube's aft end unless `position` and
`offset_m` place it. The motor's aft end, the end its stated length is counted from, sits
`overhang_m` past the tube's aft end. On a reloadable motor that is usually the aft
closure's face or the thrust flange, not the nozzle exit.

### `Rocket.add_nose`

Adds the nose cone, which goes first. `shape` is `"conical"`, `"ogive"`, `"elliptical"`,
`"power_series"`, `"parabolic_series"` or `"haack"`. For an ogive, `parameter` is the
ogive's radius ratio, by default 1, a tangent ogive. For a power series it's the exponent,
for a parabolic series `K`, and for a Haack `C`: 0, the default, is the von Kármán.

A `wall_m` makes it hollow, and leaving it out makes it solid. A `shoulder_length_m` and
`shoulder_wall_m` add a shoulder, capped at its aft end with `capped_shoulder`.

### `Rocket.add_parachute`

Adds a parachute called `name`: a canopy `diameter_m` across, or a drag area `cd_s_m2`, m²,
as RocketPy's `cd_s`. A canopy's drag coefficient is its `canopy` type's, `"flat_circular"`
by default, unless `drag_coefficient` gives one.

It opens when `trigger` fires:

- `"apogee"`.
- `"altitude"`: on the way down past `altitude_m` above the pad.
- `"time"`: at `time_s` after launch.
- `"motor_delay"`: at the ejection delay of the motor numbered `motor` (0, the first, by
  default), which needs a delay in seconds.

It is fully open `lag_s` seconds later.

With `released_by`, the number of another parachute, it is cut away once that one is fully
open, as a drogue is when the main opens. The first parachute added is 0, the second 1, and
so on. RocketPy flies only its last parachute to open, so a drogue cut away when the main
opens flies as RocketPy flies it.

An argument that doesn't apply to the choices made is refused. A `released_by` that names no
other parachute is refused when the rocket flies.

### `Rocket.add_transition`

Adds a transition `length_m` long from the part before it to `aft_diameter_m`: a
shoulder or a boattail. It is conical unless `shape` names one of the nose's shapes, and
hollow with `wall_m` unless `solid`.

### `Rocket.add_tube`

Adds a body tube `length_m` long with a wall `wall_m` thick, behind the part before it:
the rocket's diameter across, or `diameter_m`.

### `Rocket.configuration`

The motor configuration flown, by id; `None` before a motor is set.

### `Rocket.design_json`

The design as JSON text: the `hpr_design::Rocket` a rocket's JSON file holds.

### `Rocket.from_file`

A rocket read from a design file, flown in its motor configuration `configuration`, by
id. The file is an HPR design (`.hpr` or `.hprz`), an OpenRocket `.ork` file, or a rocket's
JSON (`.json`, an `hpr_design::Rocket`). Parts can't be added to it, nor a motor set;
parachutes can be added.

Left out, the configuration is the file's default, or its only one. A `.ork` file and an HPR
design mark a default; a rocket's JSON doesn't. A file with several configurations and no
default is refused, with their ids, and so is one with none.

The stages of a design fly as one stack: no stage drops away. A configuration that lights
a motor at its stage's separation, as a rocket's JSON or an HPR design can, is refused, as
`hpr sim` refuses it: flown whole, that motor would never light.

With `recovery=True`, the file's recovery devices fly as `hpr sim` flies them
(`hpr::ork::recovery`). Each opens fully at its event, with the file's drag coefficient or
OpenRocket's own. Once one opens, the rocket descends as a point under the open devices'
drag alone. They come before any added with `add_parachute`, so the file's first device is
parachute 0. A device that never opens in the configuration is named in `notes`. A file
whose devices HPR Sim can't fly is refused, with the reason. Left out, the file's devices
aren't flown.

The design's checks run on the configuration flown, as `hpr sim` runs them: a part that
runs past its parent's end, or a motor case past its mount's forward end, for example.
Each warning they find is kept in `notes`, after `design checks: `, a configuration named
by its id. A check's error is left to `Flight`, which refuses the design. Unlike `hpr sim`,
it refuses an error in any of the file's configurations, not only the one flown. Every
note is raised as a `UserWarning` too.

### `Rocket.margin`

The stability margin `time_s` after launch at `mach` and what it comes from, as a
dictionary. It holds the margin (`margin_cal`), the center of pressure (`cp_station_m`,
meters aft of the nose tip) and the slopes they come from. `mach` is 0 by default, as
`static_margin_cal`'s is.

On a rocket with one fin set behind another, `low_end` holds the same figures at the
margin's low end. Read it first, as `margin_cal` reads high there (issue #730). It's `None`
on any other rocket.

### `Rocket.mass_properties`

The mass, center of gravity and inertia `time_s` after launch, each motor burning from its own
ignition, as a dictionary of:

- `mass_kg`.
- `cg_m`: x, y, z in the body frame, where a point `s` meters aft of the nose tip is at
  `z = -s`.
- `inertia_kg_m2`: the 3×3 tensor about the center of gravity, a list of its rows.

### `Rocket.name`

The rocket's name.

### `Rocket.notes`

What reading the design file said, one line each: the `.ork` reader's warnings, an older
format version migrated, and an airframe not flown as written. Without `from_file`'s
`recovery=True`, it names the file's recovery devices, which aren't flown. With it, it
names any that never open. It names the stages that fly as one stack too, and ends with
the design checks' warnings. `from_file` raises each as a `UserWarning`. Empty for a
rocket built part by part.

### `Rocket.set_motor`

Puts the motor in the motor tube. It's refused on a rocket read with `from_file`, whose
motors are its motor configuration's.

### `Rocket.static_margin_cal`

The static stability margin, calibers, `time_s` after launch at `mach`, with the air
along the axis. It's taken in the rocket's weakest plane: a fin set of one or two fins
makes some planes weaker than others. `None` where the rocket has no normal force to find a
center of pressure from. `mach` is 0 by default, where `hpr sim` and `Flight.summary` take
their static margin. Below Mach 0.8 the fins' lift grows with the Mach number, so the margin
at Mach 0.3 reads a few hundredths of a caliber higher.

On a rocket with one fin set behind another, as a two-stage stack has, it's the margin's low
end. The margin that counts each set as if it flew alone reads high (issue #730).
`margin` gives both.

## `materials`

The built-in materials' ids, the names `Rocket`'s parts take: `"abs"`, `"kraft_phenolic"`,
`"birch_plywood"` and the rest. The Rust documentation of `hpr_design::materials` gives the
source of each one's density.
