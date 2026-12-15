# The pitch wavelength from a gyro's log

A rocket that is knocked off its path swings back and forth about it. This note asks whether that swing can be read
from a flight log's rate gyro and set against a simulator, how many logged flights carry such a gyro, and what one
public flight shows. It was written on 2026-12-01 for a planning review
([ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md)).
Trust it as a first look: one flight, a crude spectrum, no interval. Nothing here is a reading HPR Sim ships.

**In short.**

- **The swing is in the logs.** On one public flight logged at 100 Hz, the pitch and yaw rates swing through the
  whole 11 s of coast looked at, about 1 to 3 of the file's rate units (rms) on a roll that stays under 8.
- **By the linear model its wavelength doesn't need the speed.** The swing's frequency falls as the rocket slows,
  from about 2.7 Hz to under 1 Hz. The distance flown in one swing has a median of 49 m (160 ft) on the pitch axis
  and 41 m (134 ft) on the yaw axis. The stored OpenRocket run in the same repository gives 43 to 46 m (142 to
  152 ft) by the linear model, between the two.
- **A crude reading scatters.** Window by window the look gives 32 to 63 m (105 to 208 ft). A reading fit to score a
  simulator has to be built and checked on synthetic logs first.
- **The climb's tilt matters.** The log's own tilt runs from 14° to 63° in these windows, so the height climbed is
  3% to 23% short of the distance flown. A reading has to take the tilt from the log.
- **At most 32 flights carry the gyro.** 32 of the private collection's 72 flights that it doesn't exclude have a
  log with a three-axis rate gyro, 16 of them at 100 Hz or more. How many show a swing above the noise is not
  known. Counts only; the logs stay private.

## 1. What the swing measures

HPR Sim's flight is checked against a two-state linear model of this swing
([the flight equations: checked against](../physics/flight.md)). With $\bar q$ the dynamic pressure, $A$ the
reference area, $C_{N\alpha i}$ each part's normal-force slope and $\ell_i$ its lever arm aft of the center of mass,
the restoring moment for each radian of angle of attack is $K_1 = \bar q A \sum C_{N\alpha i} \ell_i$. With $I$ the
pitch moment of inertia, and the damping left out, the swing's frequency is

$$
f = \frac{1}{2\pi}\sqrt{\frac{K_1}{I}}
$$

$K_1$ grows as the speed squared, so $f$ grows as the speed $V$, and the distance flown in one swing does not depend
on the speed (**Inference**, from the model above):

$$
\lambda = \frac{V}{f} = 2\pi\sqrt{\frac{2I}{\rho A \sum C_{N\alpha i} \ell_i}}
$$

Here $\rho$ is the air's density. So $\lambda$, the pitch wavelength, holds three things: the air's density, the
rocket's pitch inertia, and the normal-force slope times the distance from the center of mass to the center of
pressure. That last product is what a stability margin is made of. A margin one caliber larger on a 4 caliber
margin shortens $\lambda$ by 11%, and on a 2 caliber margin by 18%, the slope held fixed (1 less the square root of
4/5 and of 2/3). If the extra caliber comes from a larger fin slope, the slope grows too, and the wavelength shortens by more.

$\lambda$ is a distance along the path through the air. A barometer gives height, which is the distance flown
times the cosine of the climb's angle from vertical.

The damping lowers the frequency a little, and a rolling rocket's body axes turn with it, so one axis alone shows the
swing shifted by the roll rate. Neither is handled in the look below.

## 2. One public flight, looked at

The flight is Macie XL's second, from rlhatcher/rocketry-files (MIT; commit 2ddcaf88), which
[an earlier note](public-flights-2026.md) lists. Three of its files are used, all under
`macie/flights/MRC Summer 26/`:

- `maciexl-2-et.csv`, an EasyTimer's log in AltOS's column layout: 6,174 samples at 100 Hz, with `gyro_roll`,
  `gyro_pitch`, `gyro_yaw`, `accel_x` and `tilt`, the logger's own angle from vertical in degrees. No published document gives the gyro columns' unit, and HPR Sim reads them
  as unrecognized. A count of swings needs no unit.
- `maciexl-2-sl.pf2`, a StratoLogger CF's log: 2,312 heights at 20 Hz.
- `maciexl-2-or.csv`, the flyer's stored OpenRocket run, exported with its center of pressure, center of mass,
  longitudinal moment of inertia, normal-force coefficient and angle of attack against time.

**The method (checked for this note).** The two loggers' clocks are set against each other by the ejection: the
`.pf2` header's "Drogue At: 14.25 Seconds", less 13.75 s, the EasyTimer's first jump of more than 20 m/s² between
two `accel_x` samples after 12.5 s. That is 0.50 s. Nine windows of 3 s start at 2 s, 3 s and so on to 10 s on the
EasyTimer's clock, all in the coast. In each, a fitted quadratic is taken from each rate column, a Hann window is
applied, and the strongest line of the spectrum at or above 0.5 Hz is found. The swings in the window are that
frequency times 3 s. The height climbed is the `.pf2`'s, read at the window's two ends. The distance flown is the
`.pf2`'s height steps, at 0.01 s, each over the cosine of the `tilt` column at that time.

| window (s) | tilt (°) | climbed, m (ft) | flown, m (ft) | pitch line (Hz) | flown a swing, m (ft) | yaw line (Hz) | flown a swing, m (ft) |
|---|---:|---:|---:|---:|---:|---:|---:|
| 2 to 5 | 14 to 17 | 358 (1,173) | 370 (1,216) | 2.62 | 47 (155) | 3.05 | 40 (133) |
| 3 to 6 | 14 to 18 | 312 (1,024) | 325 (1,065) | 2.75 | 39 (129) | 2.65 | 41 (134) |
| 4 to 7 | 16 to 19 | 271 (890) | 284 (931) | 2.15 | 44 (145) | 2.13 | 44 (146) |
| 5 to 8 | 16 to 21 | 233 (765) | 246 (805) | 1.35 | 60 (198) | 1.92 | 43 (140) |
| 6 to 9 | 18 to 24 | 198 (649) | 210 (690) | 1.42 | 50 (162) | 1.96 | 36 (117) |
| 7 to 10 | 19 to 28 | 163 (535) | 176 (579) | 1.27 | 46 (152) | 1.83 | 32 (105) |
| 8 to 11 | 21 to 33 | 132 (432) | 146 (480) | 1.00 | 49 (160) | 0.77 | 63 (208) |
| 9 to 12 | 24 to 45 | 101 (332) | 118 (387) | 0.75 | 52 (172) | 0.94 | 42 (138) |
| 10 to 13 | 28 to 63 | 71 (233) | 92 (302) | 0.50 | 61 (201) | 0.85 | 36 (118) |

The pitch column's median is 48.8 m (160 ft) and the yaw column's 40.9 m (134 ft). The height climbed is 96.5% of
the distance flown in the first window and 77.2% in the last. The two axes of a rocket with matching fins should
swing alike. That they differ window by window may be the method's scatter: a 3 s
window holds a swing whose frequency is falling, and a peak pick takes one line of it. The rate columns' spread in
these windows is 1.0 to 2.8 units (rms, after the quadratic is taken out). The roll column stays within 7.3 units
from 2 s to 13 s, its mean size 2.4.

**The stored run beside it.** From the exported run's own columns, the wavelength of section 1, with the slope taken
as the normal-force coefficient over the angle of attack, is 43.2 to 46.4 m (142 to 152 ft) at the nine samples
nearest 2.5 s, 3.5 s and so on to 10.5 s. The run's speed there falls from 109.6 m/s to 16.3 m/s (360 to 53 ft/s),
and the wavelength stays in that band. Its axis there is 4° to 22° off vertical, by its vertical orientation
column, which is 90° straight up; the log's tilt runs from 14° to 63° through the windows. The look's two medians sit either side of the band, so it doesn't
say whether the stored run's wavelength is long or short.

**What the look can't say.** It is no test of OpenRocket or of HPR Sim. It has no interval, and it is too coarse to
show the speed dropping out. The window, the 0.5 Hz floor and the clock offset were chosen while looking at this
flight. The tilt is the logger's own column, the angle of the rocket's axis from vertical, taken as given and taken
for the climb's angle. The stored run is the one the repository calls its prediction; the repository doesn't give
the mass as flown.

## 3. How many logs carry a rate gyro

Counted on 2026-12-01 from the private collection's manifest and its catalog of logs, by flight. A log counts when
its list of channels names three gyro or angular-rate axes. Counts only (the logs' owners allow aggregates,
[ADR-151](../decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)).

| | flights | with a three-axis rate log |
|---|---:|---:|
| the manifest | 83 | 37 |
| not excluded by the manifest | 72 | 32 |

Of the 32, 16 are in the calibration half and 16 in the held-out half. By the best sample rate a flight has: 16 at
100 Hz or more, 1 between 30 and 99 Hz, 10 between 15 and 30 Hz, and 5 under 15 Hz. The fixture report compares 60
of the 72; a pass that flew each flight as the report does put 28 of the 32 among those 60, 16 in the calibration
half and 12 held out. That pass isn't a committed check, so the first number a milestone reports should be its own.

Of the 12 public flights, 3 have a log with rate columns beside the log their apogee is read from: Macie XL's second
(above), Prometheus's TeleMega file at 100 Hz, and Juno III's telemetry at about 3 Hz, too slow for this.

HPR Sim's analyzer keeps a gyro's columns from most of its readers as angular rates. No reading or fit uses one yet,
so these traces have fed no number the project has published.

## What this suggests

- **A reading of the pitch wavelength is worth building**, as distance flown for each swing, since by the linear
  model that form drops the speed. It needs a rule for the window, the climb's tilt from the log, both transverse
  axes taken together, a way to count swings whose frequency is falling, and an interval. Section 2's crude look
  scatters by tens of percent, so the rule must be checked on synthetic logs with a known answer before any real
  flight is scored.
- **It tests the stability model in flight.** OpenRocket's 26.11 beta changed its fin and body interference and its
  margins rose about a caliber on a reporter's designs
  ([openrocket#3515](https://github.com/openrocket/openrocket/issues/3515)). HPR Sim and OpenRocket 24.12 both use
  Barrowman's factor. A caliber is 11% to 18% of the wavelength on margins of 4 and 2 calibers (section 1), which a
  reading good to a few percent could tell apart.
- **It can't name the center of pressure alone.** The wavelength also holds the pitch inertia, which comes from the
  design file's masses and not from the built rocket.
- **The slow loggers may not serve.** 15 of the 32 flights log under 30 Hz. A swing at 3 Hz has about 3 to 7
  samples a cycle at 10 to 20 Hz.

## Open questions

- How many of the collection's gyro logs show a swing that stands above the gyro's noise in the coast? This note
  looked at one public flight only.
- AltOS's `gyro_roll` column is in °/s, checked against a second logger on three public flights
  ([roll rate as flown](roll-rate-as-flown.md#1-how-the-logs-were-read), 2026-12-15). No published document says so, and
  the pitch and yaw columns were not checked. A noise floor needs their unit, and so does a tilt integrated from them.
- How far does turbulence pull the strongest line from the free swing's frequency? Synthetic flights through gusts
  would say.
- Prometheus's TeleMega file was not looked at beyond its columns' first statistics, which were nearly constant.

## Sources

All read 2026-12-01.
- rlhatcher/rocketry-files, commit 2ddcaf88: the three files named in section 2.
- [The flight equations](../physics/flight.md), for the linear model and its check, and the test
  `pitch_oscillation_matches_linear_theory` in `crates/hpr-sim/src/tests.rs`, which states the model. This note
  read no published source for the model itself.
- [openrocket#3515](https://github.com/openrocket/openrocket/issues/3515), the report of the margin's change and the
  reply of 2026-11-30.
- [The aerodynamics page](../physics/aero.md), for the interference factor HPR Sim uses.
- The private collection's manifest and catalog, counts only.
