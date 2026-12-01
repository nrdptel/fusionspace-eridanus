# The pitch wavelength from a gyro's log

A rocket that is knocked off its path swings back and forth about it. This note asks whether that swing can be read
from a flight log's rate gyro and set against a simulator, how many logged flights carry such a gyro, and what one
public flight shows. It was written on 2026-12-01 for a planning review
([ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md)).
Trust it as a first look: one flight, a crude spectrum, no interval. Nothing here is a reading HPR Sim ships.

**In short.**

- **The swing is in the logs.** On one public flight logged at 100 Hz, the pitch and yaw rates swing through the
  whole 11 s of coast looked at, about 1 to 3 of the file's rate units (rms) on a roll that stays under 8.
- **Its wavelength doesn't need the speed.** The swing's frequency falls with the rocket's speed, from about 2.7 Hz
  to under 1 Hz. The height climbed in one swing stays near 40 m (130 ft). The flyer's own stored OpenRocket run
  gives 43 to 46 m (142 to 152 ft) by the linear model, though its speeds sit 20% to 25% under the log's.
- **A crude reading scatters.** Window by window the look gives 28 to 57 m (91 to 188 ft). A reading fit to score a
  simulator has to be built and checked on synthetic logs first.
- **About 30 flights could be read.** 32 of the private collection's 72 flights that it doesn't exclude have a log
  with a three-axis rate gyro, 16 of them at 100 Hz or more. Counts only; the logs stay private.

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
4/5 and of 2/3).

The damping lowers the frequency a little, and a rolling rocket's body axes turn with it, so one axis alone shows the
swing shifted by the roll rate. Neither is handled in the look below.

## 2. One public flight, looked at

The flight is Macie XL's second, from rlhatcher/rocketry-files (MIT; commit 2ddcaf88), which
[an earlier note](public-flights-2026.md) lists. Three of its files are used, all under
`macie/flights/MRC Summer 26/`:

- `maciexl-2-et.csv`, an EasyTimer's log in AltOS's column layout: 6,174 samples at 100 Hz, with `gyro_roll`,
  `gyro_pitch`, `gyro_yaw` and `accel_x`. No published document gives the gyro columns' unit, and HPR Sim reads them
  as unrecognized. A count of swings needs no unit.
- `maciexl-2-sl.pf2`, a StratoLogger CF's log: 2,312 heights at 20 Hz.
- `maciexl-2-or.csv`, the flyer's stored OpenRocket run, exported with its center of pressure, center of mass,
  longitudinal moment of inertia, normal-force coefficient and angle of attack against time.

**The method (checked for this note).** The two loggers' clocks are set against each other by the ejection: the
`.pf2` header's "Drogue At: 14.25 Seconds", less 13.75 s, the EasyTimer's first jump of more than 20 m/s² between
two `accel_x` samples after 12.5 s. That is 0.50 s. Nine windows of 3 s start at 2 s, 3 s and so on to 10 s on the
EasyTimer's clock, all in the coast. In each, a fitted quadratic is taken from each rate column, a Hann window is
applied, and the strongest line of the spectrum at or above 0.5 Hz is found. The swings in the window are that
frequency times 3 s. The height climbed is the `.pf2`'s, read at the window's two ends.

| window (s) | climbed, m (ft) | pitch line (Hz) | height a swing, m (ft) | yaw line (Hz) | height a swing, m (ft) |
|---|---:|---:|---:|---:|---:|
| 2 to 5 | 358 (1,173) | 2.62 | 46 (149) | 3.05 | 39 (128) |
| 3 to 6 | 312 (1,024) | 2.75 | 38 (124) | 2.65 | 39 (129) |
| 4 to 7 | 271 (890) | 2.15 | 42 (138) | 2.13 | 43 (140) |
| 5 to 8 | 233 (765) | 1.35 | 57 (188) | 1.92 | 41 (133) |
| 6 to 9 | 198 (649) | 1.42 | 47 (153) | 1.96 | 34 (110) |
| 7 to 10 | 163 (535) | 1.27 | 43 (140) | 1.83 | 30 (97) |
| 8 to 11 | 132 (432) | 1.00 | 44 (144) | 0.77 | 57 (187) |
| 9 to 12 | 101 (332) | 0.75 | 45 (148) | 0.94 | 36 (118) |
| 10 to 13 | 71 (233) | 0.50 | 47 (155) | 0.85 | 28 (91) |

The pitch column's median is 45.0 m (148 ft) and the yaw column's 39.0 m (128 ft). The two axes of a rocket with
matching fins should swing alike. That they differ window by window is the method's scatter, not the rocket's: a 3 s
window holds a swing whose frequency is falling, and a peak pick takes one line of it. The rate columns' spread in
these windows is 1.0 to 2.8 units (rms, after the quadratic is taken out). The roll column stays within 7.3 units
from 2 s to 13 s, its mean size 2.4.

**The stored run beside it.** From the exported run's own columns, the wavelength of section 1, with the slope taken
as the normal-force coefficient over the angle of attack, is 43.2 to 46.4 m (142 to 152 ft) at the nine samples
nearest 2.5 s, 3.5 s and so on to 10.5 s. The run's speed there falls from 109.6 m/s to 16.3 m/s (360 to 53 ft/s),
and the wavelength stays in that band. The run's peak speed is 20% to 25% under the logs'
([the earlier note](public-flights-2026.md)), so a comparison of frequencies at one time would mostly measure that.
The heights a swing don't.

**What the look can't say.** It is no test of OpenRocket or of HPR Sim. It has no interval. The window, the 0.5 Hz
floor and the clock offset were chosen while looking at this flight. The stored run was made by the flyer before
the flight, at a mass the repository doesn't give.

## 3. How many logs carry a rate gyro

Counted on 2026-12-01 from the private collection's manifest and its catalog of logs, by flight. A log counts when
its list of channels names three gyro axes. Counts only (the logs' owners allow aggregates,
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

- **A reading of the pitch wavelength is worth building**, as height climbed for each swing, since that form drops
  the speed, the largest known error in a simulated coast. It needs a rule for the window, both transverse axes
  taken together, a way to count swings whose frequency is falling, and an interval. Section 2's crude look
  scatters by tens of percent, so the rule must be checked on synthetic logs with a known answer before any real
  flight is scored.
- **It tests the stability model in flight.** OpenRocket's 26.11 beta changed its fin and body interference and its
  margins rose about a caliber on one reporter's design
  ([openrocket#3515](https://github.com/openrocket/openrocket/issues/3515)). HPR Sim and OpenRocket 24.12 both use
  Barrowman's factor. A caliber is 11% to 18% of the wavelength on margins of 4 and 2 calibers (section 1), which a
  reading good to a few percent could tell apart.
- **It can't name the center of pressure alone.** The wavelength also holds the pitch inertia, which comes from the
  design file's masses and not from the built rocket.
- **The slow loggers may not serve.** 15 of the 32 flights log under 30 Hz. A swing at 3 Hz has about 3 to 7
  samples a cycle there.

## Open questions

- How many of the collection's gyro logs show a swing that stands above the gyro's noise in the coast? This note
  looked at one public flight only.
- What unit do AltOS's `gyro_*` CSV columns carry? A count of swings doesn't need it. A noise floor does.
- How far does turbulence pull the strongest line from the free swing's frequency? Synthetic flights through gusts
  would say.
- Prometheus's TeleMega file was not looked at beyond its columns' first statistics, which were nearly constant.

## Sources

All read 2026-12-01.
- rlhatcher/rocketry-files, commit 2ddcaf88: the three files named in section 2.
- [The flight equations](../physics/flight.md), for the linear model and its check, and the test
  `pitch_oscillation_matches_linear_theory` in `crates/hpr-sim/src/tests.rs`, which states the model.
- [openrocket#3515](https://github.com/openrocket/openrocket/issues/3515), the report of the margin's change and the
  reply of 2026-11-30.
- [The aerodynamics page](../physics/aero.md), for the interference factor HPR Sim uses.
- The private collection's manifest and catalog, counts only.
