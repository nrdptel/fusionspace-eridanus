"""Writes level-1-tracked.csv and level-1-late.csv beside this script: the invented logs a simulated
flight is laid beside in a ghost file, for the guide's example and the tests that run it.

Nothing here is a real flight. Both logs take HPR Sim's flight of the guide's Level 1 rocket, in the
1976 standard atmosphere and a 3 m/s wind from 250 degrees, so the design flown the same way is the
flight they hold, within their own noise.

- `level-1-tracked.csv`: a logger with a barometer and a receiver, from 5 s before liftoff to 5 s
  after landing. It writes a height 10 times a second, and a fix 5 times a second until 20 s after
  liftoff and once a second from there, with 0.4 m of seeded noise on each height and 1.5 m east
  and north on each fix.
- `level-1-late.csv`: a barometer alone, 5 heights a second, started 0.6 s after liftoff, so no
  liftoff can be read from it and it has no place.

A height is what a barometer set to 0 at the pad reads in the standard atmosphere, the difference in
geopotential height (US Standard Atmosphere, 1976, eq. 18), 0.2 m under the geometric one at 1 km.

Run it from the repository's root with any Python 3, naming the binary: `python3
validation/fixtures/logs/ghost/make_simulated.py target/debug/hpr`.
"""

import csv
import math
import random
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).parent
DESIGN = "validation/fixtures/ork/guides/level-1.ork"
WIND = ["--wind", "3", "--wind-from", "250"]
STEP_S = 0.1
PAD_S = 5.0
FAST_UNTIL_S = 20.0
GROUND_S = 5.0
LATE_S = 0.6
HEIGHT_NOISE_M = 0.4
FIX_NOISE_M = 1.5
LATITUDE, LONGITUDE = 39.39, -8.29
# WGS 84's semi-major axis, m, and first eccentricity squared.
AXIS_M, ECCENTRICITY_2 = 6378137.0, 6.69437999014e-3
# The Earth's radius in the standard atmosphere's geopotential height, m.
RADIUS_M = 6_356_766.0


def flown(binary: str) -> list[tuple[float, float, float, float]]:
    """Time, east, north and height above the ground, every STEP_S."""
    with tempfile.TemporaryDirectory() as folder:
        export = Path(folder) / "flown.csv"
        subprocess.run(
            [binary, "sim", DESIGN, *WIND, f"--latitude={LATITUDE}", f"--longitude={LONGITUDE}"]
            + ["--export", str(export), "--interval", str(STEP_S)],
            check=True,
            capture_output=True,
        )
        names = ["time [s]", "cg east [m]", "cg north [m]", "height above ground [m]"]
        with export.open() as file:
            rows = [tuple(float(row[name]) for name in names) for row in csv.DictReader(file)]
    even = {round(row[0] / STEP_S): row for row in reversed(rows)}
    return [even[step] for step in sorted(even)]


def main() -> None:
    rows = flown(sys.argv[1])
    start_m = rows[0][3]
    sine = math.sin(math.radians(LATITUDE))
    bend = 1.0 - ECCENTRICITY_2 * sine**2
    north_m = math.radians(1.0) * AXIS_M * (1.0 - ECCENTRICITY_2) / bend**1.5
    east_m = math.radians(1.0) * AXIS_M / math.sqrt(bend) * math.cos(math.radians(LATITUDE))

    def at(step: int) -> tuple[float, float, float]:
        _, east, north, height = rows[min(max(step, 0), len(rows) - 1)]
        climbed = height - start_m
        return east, north, RADIUS_M * climbed / (RADIUS_M + climbed)

    last = round((rows[-1][0] + GROUND_S) / STEP_S)
    fast = round(FAST_UNTIL_S / STEP_S)

    noise = random.Random(20261223)
    lines = ["Time (s),Barometric altitude AGL (m),Latitude (deg),Longitude (deg)"]
    for step in range(-round(PAD_S / STEP_S), last + 1):
        east, north, height = at(step)
        fields = [f"{step * STEP_S + PAD_S:.1f}", f"{height + noise.gauss(0.0, HEIGHT_NOISE_M):.1f}"]
        if step % (2 if step <= fast else 10) == 0:
            latitude = LATITUDE + (north + noise.gauss(0.0, FIX_NOISE_M)) / north_m
            longitude = LONGITUDE + (east + noise.gauss(0.0, FIX_NOISE_M)) / east_m
            fields += [f"{latitude:.7f}", f"{longitude:.7f}"]
        else:
            fields += ["", ""]
        lines.append(",".join(fields))
    (HERE / "level-1-tracked.csv").write_text("\n".join(lines) + "\n")

    late = round(LATE_S / STEP_S)
    lines = ["Time (s),Barometric altitude AGL (m)"]
    for step in range(late, last + 1, 2):
        height = at(step)[2] + noise.gauss(0.0, HEIGHT_NOISE_M)
        lines.append(f"{(step - late) * STEP_S:.1f},{height:.1f}")
    (HERE / "level-1-late.csv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
