"""HPR Sim's fins at large angles of attack, worked a second time in Python for `wind_response.py`
(M1.14e): the factor on a fin set's small-angle slope times `sin alpha`.

The method is `hpr_aero::fin_angle`'s (`docs/physics/aero.md`, Fins at large angles): the USAF
DATCOM's normal force of a wing of low aspect ratio (AFWAL-TR-83-3048, sections 4.1.3.3 and
4.1.3.4, method 3), put on a body by an equivalent angle of attack and averaged over roll. A pair
longer than the method takes is read as the longest it does. The charts below were read by hand apart from the
Rust tables', to about a line's width, so the two agree within the reading and not to the digit.
"""

import math

import numpy as np

# Fig. 4.1.3.4-23a and -25a, against (C1 + 1)(A/beta) cos(sweep).
PLANFORM = [0, 0.1, 0.2, 0.3, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.4, 2.8, 3.2, 3.6]
BASE_LIFT = {
    0.0: [0.90, 1.13, 1.38, 1.49, 1.57, 1.64, 1.645, 1.56, 1.38, 1.20, 1.09, 1.02, 0.97, 0.915,
          0.885, 0.86, 0.84],
    0.5: [0.80, 1.02, 1.21, 1.32, 1.40, 1.47, 1.475, 1.40, 1.28, 1.17, 1.08, 1.02, 0.97, 0.915,
          0.885, 0.86, 0.84],
    1.0: [0.50, 0.87, 1.03, 1.13, 1.20, 1.29, 1.31, 1.265, 1.19, 1.10, 1.03, 0.975, 0.935, 0.875,
          0.845, 0.825, 0.81],
}
BASE_STALL_DEG = [35, 35, 35, 35, 35, 35, 35, 34.0, 32.1, 30.0, 28.3, 26.8, 25.5, 23.6, 22.4, 21.6,
                  21.0]
# Fig. 4.1.3.4-24b, against taper.
TAPER = [0, 0.1, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
C1 = [0, 0.22, 0.47, 0.50, 0.49, 0.42, 0.30, 0.20, 0.12, 0.06, 0.02, 0]
C2 = [0, 0.25, 0.52, 0.69, 0.90, 1.07, 1.05, 1.0, 0.94, 0.89, 0.86, 0.84]
# Fig. 4.1.3.4-24a, against (C2 + 1) A tan(sweep) = 0, 1 ... 14.
LIFT_INCREMENT = {
    0.2: [-0.105, -0.10, -0.077, -0.043, 0, 0.055, 0.115, 0.177, 0.236, 0.290, 0.335, 0.365, 0.358,
          0.310, 0.22],
    0.4: [-0.105, -0.10, -0.077, -0.043, 0, 0.048, 0.098, 0.150, 0.202, 0.254, 0.298, 0.327, 0.32,
          0.275, 0.19],
    0.6: [-0.105, -0.10, -0.077, -0.043, 0, 0.04, 0.082, 0.118, 0.152, 0.183, 0.210, 0.225, 0.205,
          0.155, 0.08],
}
# Fig. 4.1.3.4-25b, left, against the same at 0, 0.5 ... 4.5; right, from 4.5 on.
STALL_FAMILY = [0, 2, 3, 4, 5, 6, 7, 8, 9, 30]
STALL_INCREMENT = [
    [10, 8.3, 6.7, 5.1, 3.7, 2.5, 1.4, 0.6, 0.1, 0],
    [8.7, 6.8, 5.2, 3.8, 2.6, 1.5, 0.7, 0, -0.3, 0],
    [7.5, 5.6, 4.0, 2.6, 1.4, 0.4, -0.3, -0.9, -0.8, 0],
    [5.4, 3.1, 1.2, -0.3, -1.4, -2.2, -2.5, -1.8, -0.8, 0],
    [3.2, 0.3, -1.7, -3.2, -4.3, -4.0, -2.9, -1.8, -0.8, 0],
    [0.4, -2.5, -4.6, -5.7, -5.1, -4.0, -2.9, -1.8, -0.8, 0],
    [-2.0, -4.9, -6.6, -6.1, -5.1, -4.0, -2.9, -1.8, -0.8, 0],
    [-3.0, -6.2, -7.0, -6.1, -5.1, -4.0, -2.9, -1.8, -0.8, 0],
    [-3.8, -6.8, -7.0, -6.1, -5.1, -4.0, -2.9, -1.8, -0.8, 0],
    [-4.3, -7.5, -7.0, -6.1, -5.1, -4.0, -2.9, -1.8, -0.8, 0],
]
SWEPT = [4.5, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
STALL_INCREMENT_SWEPT = {
    0.2: [0, 0.5, 1.6, 2.8, 4.1, 5.6, 7.4, 9.3, 11.2, 13.1, 15],
    0.4: [0, 0.3, 1.1, 2.1, 3.2, 4.6, 6.1, 7.8, 9.6, 11.5, 13.5],
    0.6: [0, 0.1, 0.4, 0.9, 1.5, 2.3, 3.2, 4.3, 5.6, 7.1, 8.6],
}
# Fig. 4.1.3.3-55a: left against tan(alpha)/tan(stall) for each J, right against its inverse.
RISE_J = [-4, -2, -1, 0, 0.15, 0.25, 0.5, 1, 1.5, 2, 2.5, 3]
RISE_AT = [0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
RISE = [
    [-1.0, -0.83, -0.65, -0.50, -0.38, -0.28, -0.18, -0.09, 0],
    [-0.42, -0.35, -0.28, -0.22, -0.16, -0.12, -0.07, -0.03, 0],
    [-0.21, -0.16, -0.12, -0.08, -0.06, -0.04, -0.02, -0.01, 0],
    [0.20, 0.23, 0.22, 0.20, 0.17, 0.13, 0.09, 0.05, 0],
    [0.59, 0.56, 0.50, 0.43, 0.35, 0.27, 0.19, 0.10, 0],
    [0.89, 0.84, 0.76, 0.66, 0.55, 0.42, 0.29, 0.15, 0],
    [1.12, 1.09, 1.01, 0.89, 0.74, 0.56, 0.38, 0.19, 0],
    [1.61, 1.61, 1.61, 1.35, 1.08, 0.81, 0.54, 0.27, 0],
    [2.0, 2.0, 2.0, 1.87, 1.50, 1.13, 0.75, 0.37, 0],
    [2.38, 2.38, 2.38, 2.38, 1.90, 1.43, 0.95, 0.47, 0],
    [2.65, 2.65, 2.65, 2.65, 2.40, 1.80, 1.18, 0.59, 0],
    [2.83, 2.83, 2.83, 2.83, 2.83, 2.13, 1.42, 0.71, 0],
]
FALL_AT = [0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0]
FALL = [0, -0.36, -0.71, -1.02, -1.27, -1.46, -1.54, -1.51, -1.42, -1.24, -0.98, -0.60, -0.25,
        -0.09, 0]
BROADSIDE = 1.2
# The largest (C1 + 1) A cos(sweep) and (C2 + 1) A tan(sweep) the method takes.
LONGEST, MOST_SWEPT = 4.0, 14.0

# The angles, rad, and Mach numbers the factor is worked at, and read between.
ALPHAS = np.radians(np.arange(0.0, 91.0, 1.0))
MACHS = [0.0, 0.2, 0.4, 0.6, 0.8]
ROLLS = 16


def read(x, xs, ys):
    return float(np.interp(x, xs, ys))


def between(value, curves):
    """`curves`, a number for each key, read at `value`."""
    keys = sorted(curves)
    return read(value, keys, [curves[key] for key in keys])


def bluntness(cross_section, thickness_ratio):
    """DATCOM's leading-edge parameter, percent of the chord: the section's height at 6% less at
    0.15%."""
    def height(x):
        half = 0.5 * thickness_ratio
        if cross_section == "square":
            return half
        if cross_section == "rounded":
            x = min(x, half)
            return math.sqrt(x * (2.0 * half - x))
        raise ValueError(f"no bluntness for a {cross_section} section")

    return 100.0 * (height(0.06) - height(0.0015))


class Pair:
    """Two fins joined at the root, at one Mach number: their normal force on their own area."""

    def __init__(self, root, tip, span, sweep, blunt, mach):
        area = 0.5 * (root + tip) * span
        aspect, taper = 2.0 * span**2 / area, tip / root
        beta = math.sqrt(1.0 - mach**2)
        tan_edge = sweep / span
        cos_edge = 1.0 / math.hypot(1.0, tan_edge)
        c1, c2 = read(taper, TAPER, C1), read(taper, TAPER, C2)
        aspect = min(aspect, LONGEST / ((c1 + 1.0) * cos_edge))
        if tan_edge > 0.0:
            aspect = min(aspect, MOST_SWEPT / ((c2 + 1.0) * tan_edge))
        tan_mid = tan_edge - 2.0 * (1.0 - taper) / (aspect * (1.0 + taper))
        self.slope = 2.0 * math.pi * aspect / (
            2.0 + math.sqrt(4.0 + (beta * aspect) ** 2 * (1.0 + tan_mid**2))
        )
        x = (c1 + 1.0) * aspect / beta * cos_edge
        y = (c2 + 1.0) * aspect * tan_edge
        base = between(blunt, {k: read(x, PLANFORM, ys) for k, ys in BASE_LIFT.items()})
        lift = base + between(
            mach, {k: read(y, range(15), ys) for k, ys in LIFT_INCREMENT.items()}
        )
        if y < 4.5:
            family = aspect * cos_edge * (1.0 + (2.0 * taper) ** 2)
            rows = [read(y, np.arange(0.0, 5.0, 0.5), row) for row in STALL_INCREMENT]
            increment = read(family, STALL_FAMILY, rows)
        else:
            increment = between(
                mach, {k: read(y, SWEPT, ys) for k, ys in STALL_INCREMENT_SWEPT.items()}
            )
        self.stall = math.radians(read(x, PLANFORM, BASE_STALL_DEG) + increment)
        self.at_stall = (
            lift / math.cos(self.stall) - 0.5 * self.slope * math.sin(2.0 * self.stall)
        ) / math.sin(self.stall) ** 2
        self.j = 0.3 * x * ((c1 + 1.0) * (c2 + 1.0) - (y / 7.0) ** 3)
        self.fall = beta**2 * self.slope / 2.3

    def coefficient(self, angle):
        if angle <= self.stall:
            ratio = math.tan(angle) / math.tan(self.stall)
            crossed = self.at_stall + read(self.j, RISE_J, [read(ratio, RISE_AT, r) for r in RISE])
        else:
            past = math.tan(self.stall) / math.tan(min(angle, math.pi / 2 - 1e-9))
            crossed = (
                self.at_stall
                + (BROADSIDE - self.at_stall) * (1.0 - past)
                + self.fall * read(past, FALL_AT, FALL)
            )
        return 0.5 * self.slope * math.sin(2.0 * angle) + crossed * math.sin(angle) ** 2


class FinAngleFactor:
    """The factor for a set of three or more trapezoidal fins on a body whose interference factor
    is `1 + radius/(span + radius)`."""

    def __init__(self, root, tip, span, sweep, body_radius, cross_section, thickness):
        taper = tip / root
        mean_chord = root * 2.0 / 3.0 * (1.0 + taper + taper**2) / (1.0 + taper)
        blunt = bluntness(cross_section, thickness / mean_chord)
        interference = 1.0 + body_radius / (span + body_radius)
        across = np.sin((np.arange(ROLLS) + 0.5) * 0.5 * math.pi / ROLLS)
        self.rows = []
        for mach in MACHS:
            pair = Pair(root, tip, span, sweep, blunt, mach)
            row = [1.0]
            for alpha in ALPHAS[1:]:
                sin, cos = math.sin(alpha), max(math.cos(alpha), 1e-12)
                force = sum(
                    s * (cos**2 + (sin * s) ** 2)
                    * pair.coefficient(math.atan(interference * s * sin / cos))
                    for s in across
                )
                row.append(force / float(np.sum(across**2)) / (interference * pair.slope * sin))
            self.rows.append([float(factor) for factor in row])

    def at(self, mach, alpha):
        """The factor at `mach` and `alpha`, rad: a flight asks for it some millions of times."""
        weight = min(max((1.2 - mach) / 0.4, 0.0), 1.0)
        degrees = math.degrees(min(alpha, math.pi - alpha))
        a = min(int(degrees), 89)
        along = degrees - a
        up = min(mach, 0.8) / 0.2
        m = min(int(up), 3)
        up -= m
        low, high = self.rows[m], self.rows[m + 1]
        factor = (1.0 - up) * (low[a] + along * (low[a + 1] - low[a])) + up * (
            high[a] + along * (high[a + 1] - high[a])
        )
        return 1.0 + weight * (factor - 1.0)


if __name__ == "__main__":
    # DATCOM's worked example (section 4.1.3.3): a delta wing of aspect ratio 2 at Mach 0.2.
    delta = Pair(2.0, 0.0, 1.0, 2.0, 1.38, 0.2)
    for degrees, printed in [(10, 0.463), (20, 0.994), (30, 1.441), (40, 1.400), (60, 1.080)]:
        got = delta.coefficient(math.radians(degrees))
        print(f"{degrees} deg: {got:.3f}, printed {printed}")
