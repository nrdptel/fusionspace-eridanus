"""Read measured base drag of cylinders with flat bases from three NACA and NASA reports.

A fourth part, `JETS` below, is typed: Cubbage's other jets read by eye, and the jets other
reports measured, as this project's research notes hold them.

The three reports are works of the US government, in the public domain:

- P: S. G. Powers, J. K. Huffman and C. H. Fox, NASA TP-2638, 1986. Table 4(a), printed p. 45
  (PDF p. 46): a sealed blunt base on a strut in a wind tunnel, Mach 0.30 to 0.82.
- C: J. M. Cubbage, NACA RM L56C21, 1956. Fig. 11(a), printed p. 36 (PDF p. 37), the curve for no
  jet flow; Fig. 13, printed pp. 43 and 44 (PDF pp. 44 and 45), the diamonds for a jet
  total-pressure ratio H_j/p_inf of 2 and the dashed line for no jet flow. An annular base around
  an open nozzle, in a slotted tunnel, Mach 0.6 to 1.25.
- H: R. G. Hart, NACA RM L52E06, 1952. Fig. 8, printed p. 16 (PDF p. 17): base drag coefficient of
  a free-flying body without fins (A, solid) and with four fins (C, dashed), Mach 0.7 to 1.25.

Table 4(a) is typed out below, copied by eye from the page. As a check the script integrates the
22 base orifices beyond the center over the base by the report's own rule (straight between
orifices, the outermost value carried to the edge: pp. 10 and 11) and compares it with C_Db: the
four agree to 0.0001 when all four rows of orifices are taken as one profile in order of radius.

The figures are read like this:

1. Render the page with `pdftoppm -r 300 -gray`, the scans' own resolution. The frames' corners
   below are seeds: moving them by 4 to 6 px moves no value by more than 0.001.
2. Axes. Along each grid line, every 12 px, a strip 13 px long gives one darkness-weighted
   center if the line is dark across it. One affine map from pixels to plot units is fitted to
   all of the centers of both sets of lines, so it takes out the scan's turn and skew; centers
   more than 2.5 px off are dropped and the fit repeated. The residual is reported.
3. Curves (Figs. 8 and 11). In each column the dark runs are found, their edges interpolated
   between pixels at the threshold. The curve is followed from a seed in each of its stretches,
   taking the run nearest a line through its last points (within 3 px). Columns on a vertical
   grid line are skipped. A run merged with a horizontal grid line gives the curve's center from
   the edge that sticks out, less half the curve's thickness. At each Mach number the value is a
   least-squares parabola through the centers within 25 px (a straight line where the curve is
   there on one side only).
4. Symbols (Fig. 13). The outline is matched with a drawn diamond of the same shape, in steps of
   a quarter pixel; the plotted point is the dot inside it. The value is the dot's, and the
   outline's center is its check, as is the dot's reading of d_j/d_b on the other axis.
5. The dashed line in Fig. 13 is the median of its clear columns over the whole width.

Usage, from the repository's root:

    python3 validation/oracles/naca/flat_base_pressure.py POWERS.pdf CUBBAGE.pdf HART.pdf \\
        > validation/fixtures/aero/flat-base-pressure.json

`--report` prints the axes' residuals and each reading's checks to stderr.
Needs pdftoppm (poppler) on PATH, numpy and Pillow. It runs in a few seconds.
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

DPI = 300
DARK = 140.0  # grey level below which a pixel is ink; the paper is about 245
LINE_STEP = 12
LINE_HALF = 6
FIT_HALF_PX = 25
MAX_GAP_PX = 12  # a curve is followed no further past a gap than this

# Frames: corner seeds in 300 dpi pixels (top left, top right, bottom left, bottom right), the
# values of the first and last grid lines, and the number of intervals between them.
FRAMES = {
    "fig8": {
        "corners": [(469, 1806), (1901, 1810), (470, 2518), (1896, 2517)],
        "x": (0.6, 1.4, 16),
        "y": (0.32, 0.0, 8),
    },
    "fig11": {
        "corners": [(410, 618), (1162, 612), (414, 1458), (1167, 1456)],
        "x": (0.5, 1.3, 8),
        "y": (0.72, 0.0, 9),
    },
    "fig13a": {
        "corners": [(800, 399), (1850, 395), (804, 2275), (1856, 2269)],
        "x": (0.0, 1.0, 5),
        "y": (0.9, 0.0, 9),
    },
    "fig13b": {
        "corners": [(702, 374), (1761, 362), (725, 2272), (1789, 2260)],
        "x": (0.0, 1.0, 5),
        "y": (0.9, 0.0, 9),
    },
}


# A diamond of unit half-diagonal, as 160 points along its outline.
_SIDE = np.linspace(0, 1, 40, endpoint=False)
RING = np.concatenate([
    np.column_stack([_SIDE, 1 - _SIDE]),
    np.column_stack([1 - _SIDE, -_SIDE]),
    np.column_stack([-_SIDE, _SIDE - 1]),
    np.column_stack([_SIDE - 1, _SIDE]),
])


def render(pdf: Path, page: int) -> np.ndarray:
    exe = shutil.which("pdftoppm")
    if exe is None:
        sys.exit("pdftoppm not found on PATH")
    with tempfile.TemporaryDirectory() as tmp:
        stem = Path(tmp) / "p"
        subprocess.run(
            [exe, "-r", str(DPI), "-gray", "-f", str(page), "-l", str(page), str(pdf), str(stem)],
            check=True,
        )
        (out,) = list(Path(tmp).glob("p*.pgm"))
        return np.array(Image.open(out)).astype(float)


def runs(column: np.ndarray, first_row: int) -> list[tuple[float, float]]:
    """Ink runs in a column as (top, bottom), interpolated to where the grey crosses DARK."""
    ink = column < DARK
    out, i, n = [], 1, len(column) - 1
    while i < n:
        if not ink[i]:
            i += 1
            continue
        j = i
        while j < n and ink[j]:
            j += 1
        top = i - (DARK - column[i]) / max(column[i - 1] - column[i], 1.0)
        bottom = j - 1 + (DARK - column[j - 1]) / max(column[j] - column[j - 1], 1.0)
        out.append((first_row + top, first_row + bottom))
        i = j
    return out


class Axes:
    """The affine map from pixels to plot units, fitted to a frame's grid lines."""

    def __init__(self, img: np.ndarray, frame: dict):
        self.img = img
        tl, tr, bl, br = (np.array(c, float) for c in frame["corners"])
        self.vertical = self._lines(tl, tr, bl, br, frame["x"], along_y=True)
        self.horizontal = self._lines(tl, bl, tr, br, frame["y"], along_y=False)
        self.x_coef, self.x_rms, self.x_kept = self._fit(self.vertical)
        self.y_coef, self.y_rms, self.y_kept = self._fit(self.horizontal)
        self.inverse = np.linalg.inv(np.array([self.x_coef[:2], self.y_coef[:2]]))
        x0, x1, nx = frame["x"]
        y0, y1, ny = frame["y"]
        self.x_values = np.linspace(x0, x1, nx + 1)
        self.y_values = np.linspace(y0, y1, ny + 1)

    def _lines(self, a0, a1, b0, b1, scale, along_y):
        """Points (px, py, value) on each grid line; it runs from the a edge to the b edge."""
        first, last, n = scale
        points = []
        for k in range(n + 1):
            a = a0 + (a1 - a0) * k / n
            b = b0 + (b1 - b0) * k / n
            value = first + (last - first) * k / n
            length = np.hypot(*(b - a))
            for s in np.arange(LINE_STEP, length - LINE_STEP, LINE_STEP):
                px, py = a + (b - a) * s / length
                c = self._center(px, py, along_y)
                if c is not None:
                    points.append((c, py, value) if along_y else (px, c, value))
        return np.array(points)

    def _center(self, px, py, along_y):
        ix, iy, w, h = int(round(px)), int(round(py)), 9, LINE_HALF
        if along_y:
            strip = self.img[iy - h : iy + h + 1, ix - w : ix + w + 1]
            base = ix - w
        else:
            strip = self.img[iy - w : iy + w + 1, ix - h : ix + h + 1].T
            base = iy - w
        ink = (strip < DARK + 20).mean(0) >= 0.9
        found = np.flatnonzero(ink)
        # One run, at most 7 px thick, clear of the strip's ends: a line and nothing beside it.
        if len(found) == 0 or found[-1] - found[0] + 1 != len(found) or len(found) > 7:
            return None
        lo, hi = found[0] - 1, found[-1] + 2
        if lo < 0 or hi > strip.shape[1]:
            return None
        weight = np.clip(245.0 - strip[:, lo:hi].mean(0), 0, None)
        return base + float((np.arange(lo, hi) * weight).sum() / weight.sum())

    @staticmethod
    def _fit(points):
        keep = np.ones(len(points), bool)
        for _ in range(4):
            m = np.column_stack([points[:, 0], points[:, 1], np.ones(len(points))])
            coef, *_ = np.linalg.lstsq(m[keep], points[keep, 2], rcond=None)
            residual_px = (m @ coef - points[:, 2]) / np.hypot(coef[0], coef[1])
            keep = np.abs(residual_px) <= 2.5
        return coef, float(np.sqrt(np.mean(residual_px[keep] ** 2))), (int(keep.sum()), len(keep))

    def value(self, px, py) -> tuple[float, float]:
        p = np.array([px, py, 1.0])
        return float(self.x_coef @ p), float(self.y_coef @ p)

    def pixel(self, x, y) -> tuple[float, float]:
        px, py = self.inverse @ np.array([x - self.x_coef[2], y - self.y_coef[2]])
        return float(px), float(py)

    def x_lines_near(self, py) -> np.ndarray:
        a, b, c = self.x_coef
        return (self.x_values - c - b * py) / a

    def y_lines_at(self, px) -> np.ndarray:
        a, b, c = self.y_coef
        return (self.y_values - c - a * px) / b

    def per_px(self) -> float:
        return float(np.hypot(self.y_coef[0], self.y_coef[1]))

    def report(self) -> str:
        return (
            f"x residual {self.x_rms:.2f} px rms, {self.x_kept[0]} of {self.x_kept[1]} centers; "
            f"y residual {self.y_rms:.2f} px rms, {self.y_kept[0]} of {self.y_kept[1]} centers; "
            f"{self.per_px():.6f} per px"
        )


def candidates(ax: Axes, px: int, py: float, thickness: float, slope: float):
    """Possible curve centers in a column within 30 px of py: (row, clear of grid lines)."""
    top = int(py) - 30
    half = thickness / 2 * np.hypot(1.0, slope)
    lines = ax.y_lines_at(px)
    out = []
    for t, b in runs(ax.img[top : top + 61, px], top):
        near = [g for g in lines if t - 0.5 <= g <= b + 0.5]
        if not near:
            if b - t <= 6 * half + 4:
                out.append(((t + b) / 2, True))
            continue
        above, below = near[0] - t, b - near[0]
        if above > 1.8 and below > 1.8 or max(above, below) <= 1.8:
            out.append(((t + b) / 2, False))
        elif above > 1.8:
            out.append((t + half, False))
        else:
            out.append((b - half, False))
    return out


def follow(ax: Axes, seed: tuple[float, float], x_span: tuple[float, float], thickness: float):
    """Follow a curve both ways from a seed in plot units: {column: (row, clear, slope)}."""
    found = {}
    sx, sy = ax.pixel(*seed)
    for step in (1, -1):
        history = [(sx, sy)]
        px, missed = int(round(sx)) + (1 if step > 0 else 2), 0
        while missed <= MAX_GAP_PX:
            px += step
            recent = np.array(history[-20:])
            settled = len(recent) >= 8
            if settled:
                line = np.polyfit(recent[:, 0], recent[:, 1], 1)
                guess, slope = float(np.polyval(line, px)), float(line[0])
            else:
                guess, slope = history[-1][1], 0.0
            if not x_span[0] <= ax.value(px, guess)[0] <= x_span[1]:
                break
            if np.abs(ax.x_lines_near(guess) - px).min() <= 3.5:
                continue
            reach = 3.0 if settled else 8.0
            near = [c for c in candidates(ax, px, guess, thickness, slope)
                    if abs(c[0] - guess) <= reach]
            if not near:
                missed += 1
                continue
            row, clear = min(near, key=lambda c: abs(c[0] - guess))
            found[px] = (row, clear, slope)
            history.append((px, row))
            missed = 0
    return found


def track(ax: Axes, seeds, x_span: tuple[float, float]):
    """A curve from one seed for each of its stretches: arrays of column, row and clearness."""
    thickness = 3.0
    for _ in range(2):  # the second pass uses the thickness measured in the first
        found = {}
        for seed in seeds:
            for px, point in follow(ax, seed, x_span, thickness).items():
                if px in found and abs(found[px][0] - point[0]) > 1.0:
                    sys.exit(f"two seeds of one curve disagree in column {px}")
                found[px] = point
        widths = []
        for px, (row, clear, slope) in found.items():
            if clear:
                top = int(row) - 15
                widths += [(b - t) / np.hypot(1.0, slope)
                           for t, b in runs(ax.img[top : top + 31, px], top) if t <= row <= b]
        thickness = float(np.median(widths))
    columns = np.array(sorted(found))
    rows = np.array([found[c][0] for c in columns])
    clear = np.array([found[c][1] for c in columns])
    return columns, rows, clear, thickness


def read_curve(ax: Axes, curve, x: float) -> dict | None:
    """The curve's value at x, from a fit to its centers within FIT_HALF_PX."""
    columns, rows, clear, _ = curve
    row = float(np.interp(ax.pixel(x, 0.15)[0], columns, rows))
    for _ in range(3):  # the column of a Mach number depends a little on the row
        px = ax.pixel(x, ax.value(ax.pixel(x, 0.15)[0], row)[1])[0]
        near = np.abs(columns - px) <= FIT_HALF_PX
        left, right = (columns[near] < px).sum(), (columns[near] > px).sum()
        if near.sum() < 8 or min(np.abs(columns - px)) > 8:
            return None
        order = 2 if min(left, right) >= 4 else 1
        use = np.flatnonzero(near)
        for _ in range(2):
            fit = np.polyfit(columns[use] - px, rows[use], order)
            off = np.abs(rows[use] - np.polyval(fit, columns[use] - px))
            use = use[off <= 1.5]
        row = float(fit[-1])
    off = rows[use] - np.polyval(fit, columns[use] - px)
    return {
        "value": ax.value(px, row)[1],
        "scatter_px": float(np.sqrt(np.mean(off**2))),
        "columns": len(use),
        "clear": int(clear[use].sum()),
        "one_sided": order == 1,
    }


def sample(img: np.ndarray, x: np.ndarray, y: np.ndarray) -> np.ndarray:
    ix, iy = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - ix, y - iy
    return (
        img[iy, ix] * (1 - fx) * (1 - fy)
        + img[iy, ix + 1] * fx * (1 - fy)
        + img[iy + 1, ix] * (1 - fx) * fy
        + img[iy + 1, ix + 1] * fx * fy
    )


def read_diamond(ax: Axes, x: float, y_seed: float) -> dict:
    """The dot inside the diamond near (x, y_seed), and the outline's own center."""
    px, py = ax.pixel(x, y_seed)
    darkness = np.clip((245.0 - ax.img) / 245.0, 0, 0.6)
    best = (-1.0, 0.0, 0.0, 0.0)
    # Whole pixels first, then quarter pixels around the best.
    for reach_x, reach_y, step, halves in ((8, 12, 1.0, (16.0, 18.0)), (1, 1, 0.25, None)):
        _, x0, y0, h0 = best if halves is None else (0, px, py, 0)
        for half in halves or np.arange(h0 - 2, h0 + 2.1, 0.5):
            for dx in np.arange(-reach_x, reach_x + step / 2, step):
                for dy in np.arange(-reach_y, reach_y + step / 2, step):
                    ring = np.array([x0 + dx, y0 + dy]) + half * RING
                    mean = float(sample(darkness, ring[:, 0], ring[:, 1]).mean())
                    if mean > best[0]:
                        best = (mean, x0 + dx, y0 + dy, half)
    _, cx, cy, _ = best
    ix, iy = int(round(cx)), int(round(cy))
    box = np.clip(200.0 - ax.img[iy - 5 : iy + 6, ix - 5 : ix + 6], 0, None)
    # The dot is the darkest pixel of the middle and what surrounds it.
    ky, kx = np.unravel_index(np.argmax(box), box.shape)
    gy, gx = np.mgrid[0:11, 0:11]
    dot = box * (np.hypot(gx - kx, gy - ky) <= 3)
    if dot.sum() < 100:
        sys.exit(f"no dot in the diamond at x = {x}")
    dx = ix - 5 + float((gx * dot).sum() / dot.sum())
    dy = iy - 5 + float((gy * dot).sum() / dot.sum())
    ratio, value = ax.value(dx, dy)
    return {
        "value": value,
        "x_read": ratio,
        "outline": ax.value(cx, cy)[1],
    }


def read_level(ax: Axes, y_seed: float) -> tuple[float, float, int]:
    """A dashed horizontal line: the median of its clear columns, their scatter and their count."""
    values = []
    for px in range(int(ax.pixel(0.02, y_seed)[0]), int(ax.pixel(0.98, y_seed)[0])):
        py = ax.pixel(ax.value(px, 0)[0], y_seed)[1]
        if np.abs(ax.x_lines_near(py) - px).min() <= 5:
            continue
        top = int(py) - 10
        for t, b in runs(ax.img[top : top + 21, px], top):
            if b - t <= 6:
                values.append(ax.value(px, (t + b) / 2)[1])
    values = np.array(values)
    middle = float(np.median(values))
    near = np.abs(values - middle) <= 3 * ax.per_px()
    return middle, float(values[near].std()), int(near.sum())


# NASA TP-2638, Table 4(a), printed p. 45, columns W011 to W014, copied from the page.
TABLE_4A = {
    "point": ["W011", "W012", "W013", "W014"],
    "mach": [0.30, 0.50, 0.71, 0.82],
    "alpha_deg": [0.17, 0.19, 0.23, 0.30],
    "base_drag": [0.1531, 0.1576, 0.1615, 0.1720],
    "reynolds_millions": [20.02, 30.57, 37.48, 40.17],
}
# The base orifices of the same columns, WC1 to WC23, for the check against C_Db.
TABLE_4A_CP = """
-0.1430 -0.1669 -0.1627 -0.1706
-0.1867 -0.1901 -0.1903 -0.1904
-0.1936 -0.1938 -0.1934 -0.1907
-0.1926 -0.1951 -0.1920 -0.1912
-0.1880 -0.1914 -0.1878 -0.1902
-0.1785 -0.1810 -0.1846 -0.1835
-0.1658 -0.1685 -0.1715 -0.1743
-0.1869 -0.1906 -0.1890 -0.1776
-0.1897 -0.1931 -0.1920 -0.1699
-0.1919 -0.1947 -0.1862 -0.1628
-0.1822 -0.1866 -0.1800 -0.1518
-0.1600 -0.1644 -0.1672 -0.1428
-0.1536 -0.1642 -0.1739 -0.1867
-0.1447 -0.1548 -0.1670 -0.1845
-0.1293 -0.1367 -0.1632 -0.1763
-0.1227 -0.1329 -0.1534 -0.1702
-0.1170 -0.1229 -0.1447 -0.1588
-0.1565 -0.1629 -0.1596 -0.1953
-0.1509 -0.1561 -0.1549 -0.1941
-0.1481 -0.1455 -0.1401 -0.1846
-0.1384 -0.1412 -0.1436 -0.1732
-0.1325 -0.1377 -0.1344 -0.1679
-0.1251 -0.1292 -0.1294 -0.1615
"""
# Table 2(d), printed p. 26: radii over the base radius on the four rows, WC2 on; WC1 is the center.
TABLE_2D_RADII = [
    [0.150, 0.290, 0.430, 0.570, 0.710, 0.850],
    [0.185, 0.325, 0.465, 0.605, 0.885],
    [0.220, 0.360, 0.640, 0.780, 0.920],
    [0.255, 0.395, 0.535, 0.675, 0.815, 0.955],
]


def integrate_table_4a() -> list[float]:
    """Base drag from the orifices, all four rows taken as one profile in order of radius:
    straight between neighbors, the outermost value kept to the edge."""
    cp = np.array([[float(v) for v in line.split()] for line in TABLE_4A_CP.split("\n") if line])
    radii = np.array([0.0] + [r for row in TABLE_2D_RADII for r in row])
    order = np.argsort(radii)
    fine = np.linspace(0, 1, 2001)
    return [
        -float(np.trapezoid(2 * fine * np.interp(fine, radii[order], cp[order, column]), fine))
        for column in range(4)
    ]


# One seed for each stretch of a curve, in plot coordinates, from a look at the figure.
HART_A = [(0.75, 0.155), (1.17, 0.224)]
HART_C = [(0.69, 0.117), (0.745, 0.1165), (0.80, 0.117), (0.86, 0.119), (0.92, 0.128),
          (0.955, 0.146), (1.03, 0.215), (1.08, 0.210)]
CUBBAGE_NO_JET = [(0.65, 0.120), (0.76, 0.125), (0.87, 0.135), (0.98, 0.163), (1.07, 0.215),
                  (1.15, 0.223), (1.23, 0.206)]
JET_RATIOS = (0.25, 0.45, 0.65, 0.75)
# Mach number, frame, PDF page, seeds of the four diamonds and of the dashed line.
CUBBAGE_JET = [
    (0.90, "fig13a", 44, (0.160, 0.195, 0.275, 0.298), 0.14),
    (1.10, "fig13b", 45, (0.247, 0.410, 0.535, 0.560), 0.22),
]
# Jets read by eye or taken from the project's research notes, all from a flat base with the exit's
# pressure 0.5 to 1.6 times the outside air's and an exit Mach number to 3.5: where hobby motors'
# exits sit near sea level (0.54 to 1.53 times it, exit Mach 2.2 to 3.2;
# docs/research/power-on-base-drag.md, section 1). Left out, with what they would add: Henry and
# Cahn's heated jets, which the notes give as differences from the cold ones and which stay inside
# the range, and Cubbage's Fig. 10(b), the 5 deg jets of Fig. 11(c) again.
#
# Cubbage, Figs. 11(a) and 11(b): a sonic exit, jet total-pressure ratio 2, the straight nozzle
# (0 deg). (Mach number, annulus_cp). Mach 0.9 and 1.1 are in the set read from Fig. 13.
CUBBAGE_SONIC_CURVES = {
    0.65: [(0.60, -0.20), (0.70, -0.217), (0.80, -0.235), (1.00, -0.52), (1.20, -0.513)],
    0.75: [(0.60, -0.232), (0.70, -0.222), (0.80, -0.235), (1.00, -0.54), (1.20, -0.54)],
}
# Fig. 11(c): a Mach 2 exit 0.75 of the base across, by jet total pressure over the outside
# air's (4, 6, 8) and nozzle half-angle in degrees. A curve starts where the report's does.
CUBBAGE_MACH_2 = {
    (4, 5): [(0.62, -0.292), (0.70, -0.278), (0.80, -0.265), (0.90, -0.262), (1.00, -0.775),
             (1.10, -0.63), (1.20, -0.552)],
    (4, 12): [(0.60, -0.343), (0.70, -0.312), (0.80, -0.287), (0.90, -0.305), (1.00, -0.665),
              (1.10, -0.617), (1.20, -0.565)],
    (4, 25): [(0.62, -0.388), (0.70, -0.37), (0.80, -0.351), (0.90, -0.395), (1.00, -0.59),
              (1.10, -0.515), (1.20, -0.477)],
    (6, 5): [(1.00, -0.755), (1.10, -0.513), (1.20, -0.483)],
    (6, 12): [(1.00, -0.57), (1.10, -0.503), (1.20, -0.47)],
    (6, 25): [(0.63, -0.42), (0.70, -0.378), (0.80, -0.333), (0.90, -0.33), (1.00, -0.44),
              (1.10, -0.368), (1.20, -0.347)],
    (8, 5): [(1.00, -0.655), (1.10, -0.48), (1.20, -0.425)],
    (8, 12): [(1.00, -0.452), (1.10, -0.40), (1.20, -0.378)],
    (8, 25): [(1.02, -0.265), (1.10, -0.258), (1.20, -0.265)],
}
# The other rigs: (Mach number, exit over base diameter, exit Mach number, exit over outside
# pressure, annulus_cp, its reading uncertainty).
OTHER_JETS = {
    "henry-cahn-1956": [
        (0.80, 0.248, 1.0, 1.06, -0.19, 0.01), (0.80, 0.351, 1.0, 1.06, -0.22, 0.01),
        (0.90, 0.248, 1.0, 1.06, -0.20, 0.01), (0.90, 0.351, 1.0, 1.06, -0.23, 0.01),
        (1.00, 0.248, 1.0, 1.06, -0.23, 0.01), (1.00, 0.351, 1.0, 1.06, -0.23, 0.01),
        (1.10, 0.248, 1.0, 1.06, -0.30, 0.01), (1.10, 0.351, 1.0, 1.06, -0.30, 0.01),
    ],
    "scott-slocumb-1959": [
        (0.90, 0.225, 1.0, 1.06, -0.18, 0.02), (0.90, 0.32, 1.0, 1.06, -0.19, 0.02),
        (0.90, 0.45, 1.0, 1.06, -0.21, 0.02), (1.00, 0.225, 1.0, 1.06, -0.20, 0.02),
        (1.00, 0.32, 1.0, 1.06, -0.22, 0.02), (1.00, 0.45, 1.0, 1.06, -0.28, 0.02),
        (1.10, 0.225, 1.0, 1.06, -0.23, 0.02),
    ],
    # The report plots base drag, 0.183, 0.282 and 0.284; the pressure is worked back from it.
    "nelson-scott-1958": [
        (0.88, 0.625, 1.0, 1.06, -0.300, 0.016), (0.98, 0.625, 1.0, 1.06, -0.463, 0.016),
        (1.19, 0.625, 1.0, 1.06, -0.466, 0.016),
    ],
}
# Bromm and O'Donnell, Fig. 4: a conical nozzle 0.75 of the base across. annulus_cp at an exit
# pressure of 0.6, 1.0 and 1.5 times the outside air's, by free-stream Mach number, nozzle
# half-angle in degrees and exit Mach number; read off the page at 330 dpi, each to 0.01.
# The Mach 2.41 curves' pressure axis is squeezed 2.5 times more than the other two parts'.
BROMM_PRESSURES = (0.6, 1.0, 1.5)
BROMM = {
    (1.62, 10, 2.5): (-0.34, -0.302, -0.247), (1.62, 10, 3.0): (-0.34, -0.302, -0.247),
    (1.62, 10, 3.5): (-0.345, -0.315, -0.26),
    (1.62, 20, 2.5): (-0.258, -0.215, -0.155), (1.62, 20, 3.0): (-0.28, -0.215, -0.155),
    (1.62, 20, 3.5): (-0.292, -0.215, -0.16),
    (1.94, 10, 2.5): (-0.245, -0.225, -0.213), (1.94, 10, 3.0): (-0.25, -0.232, -0.213),
    (1.94, 10, 3.5): (-0.255, -0.245, -0.228),
    (1.94, 20, 2.5): (-0.196, -0.14, -0.116), (1.94, 20, 3.0): (-0.186, -0.184, -0.14),
    (1.94, 20, 3.5): (-0.22, -0.183, -0.146),
    (2.41, 10, 2.5): (-0.149, -0.141, -0.125), (2.41, 10, 3.0): (-0.148, -0.134, -0.13),
    (2.41, 10, 3.5): (-0.157, -0.15, -0.143),
    (2.41, 20, 2.5): (-0.13, -0.099, -0.07), (2.41, 20, 3.0): (-0.135, -0.094, -0.082),
    (2.41, 20, 3.5): (-0.143, -0.116, -0.106),
}
# Reid and Hastings at Mach 2, exit Mach number 2, as MIL-HDBK-762 redraws them in Fig. 5-146:
# the base's pressure over the outside air's at the same three exit pressures, by exit over base
# diameter; read off the page, each to 0.01.
REID_HASTINGS = {
    0.2: (0.510, 0.433, 0.345), 0.4: (0.178, 0.208, 0.252),
    0.6: (0.225, 0.285, 0.352), 0.8: (0.283, 0.367, 0.452),
}
# Lockheed's tables of base pressure on a 1.500 in body: run, Mach number, base over outside
# pressure, exit over outside pressure, exit Mach number, exit radius in inches.
LOCKHEED_BODY_DIAMETER_IN = 1.500
LOCKHEED = {
    "ma-10f-cold": [
        ("356", 0.888, 0.8457, 1.364, 2.901, 0.3500),
        ("541", 0.894, 0.8268, 1.4985, 2.977, 0.3486),
        ("533", 1.195, 0.5685, 1.2885, 2.976, 0.3486),
    ],
    "fa-22-hot": [
        ("4/6", 0.898, 0.8471, 1.055, 3.195, 0.3558),
        ("13/5", 0.903, 0.8567, 1.553, 2.921, 0.3508),
        ("14/7", 0.898, 0.9042, 1.613, 2.388, 0.3453),
        ("6/6", 1.200, 0.6423, 1.095, 3.193, 0.3558),
        ("16/5", 1.201, 0.6264, 1.104, 2.923, 0.3508),
        ("18/6", 1.200, 0.6797, 1.465, 2.931, 0.3558),
    ],
}
HART_MACH = (0.70, 0.80, 0.90, 0.95, 1.00, 1.05, 1.10, 1.20, 1.25)
CUBBAGE_MACH = (0.60, 0.70, 0.80, 0.90, 1.00, 1.10, 1.20, 1.25)

POWERS = ("S. G. Powers, J. K. Huffman and C. H. Fox, Jr., Flight and Wind-Tunnel Measurements "
          "Showing Base Drag Reduction Provided by a Trailing Disk for High Reynolds Number "
          "Turbulent Flow for Subsonic and Transonic Mach Numbers, NASA TP-2638, 1986")
CUBBAGE = ("J. M. Cubbage, Jr., Jet Effects on Base and Afterbody Pressures of a Cylindrical "
           "Afterbody at Transonic Speeds, NACA RM L56C21, 1956")
HART = ("R. G. Hart, Effects of Stabilizing Fins and a Rear-Support Sting on the Base Pressures "
        "of a Body of Revolution in Free Flight at Mach Numbers from 0.7 to 1.3, NACA RM L52E06, "
        "1952")
PECK = ("R. F. Peck, Flight Measurements of Base Pressure on Bodies of Revolution With and "
        "Without Simulated Rocket Chambers, NACA TN 3372, 1955")

CUBBAGE_SETUP = {
    "body": "a 2.00 in cylinder with no nose: a tube run through the tunnel's inlet bell and "
            "throat to the test section (Figs. 1(b) and 3(a), printed pp. 16 and 18)",
    "support": "held from upstream by the tube itself; nothing behind the base. Slotted tunnel, "
               "8.5 by 12 in, the model 3.1% of its area; no wall correction (printed p. 7)",
    "boundary_layer": "fully turbulent, close to a 1/7-power profile, about 20% of the base "
                      "diameter thick, surveyed 5.5 in ahead of the base (printed p. 7, Fig. 6)",
    "pressure_measured": "one orifice, 0.055 in from the outer edge of the base (printed p. 5)",
    "fins": None,
    "reynolds": "3.4 to 4.2 million per foot (printed p. 2)",
}
CUBBAGE_LIMITS = (
    "At Mach 1.0 the report says the pressure may be too low, so the drag too high, from the "
    "tunnel's walls, and that jet-off values just above Mach 1 may be affected too (printed p. 6)"
)

OTHER_SOURCES = {
    "henry-cahn-1956": {
        "report": "B. Z. Henry, Jr. and M. S. Cahn, Additional Results of an Investigation at "
                  "Transonic Speeds to Determine the Effects of a Heated Propulsive Jet on the "
                  "Drag Characteristics of a Series of Related Afterbodies, NACA RM L56G12, 1956",
        "url": "https://ntrs.nasa.gov/citations/19930089293",
        "where": "Fig. 4(c) and (g), printed pp. 16 and 20: the cold jets at a total-pressure "
                 "ratio of 2, on a cylinder 0.3% of its tunnel's area",
    },
    "scott-slocumb-1959": {
        "report": "W. R. Scott and T. H. Slocumb, Jr., Jet Effects on the Base Pressure of a "
                  "Cylindrical Afterbody With Multiple-Jet Exits, NASA Memo 3-10-59L, 1959",
        "url": "https://ntrs.nasa.gov/citations/19980230684",
        "where": "Figs. 3 and 10: the single cold jets at a total-pressure ratio of 2",
    },
    "nelson-scott-1958": {
        "report": "W. J. Nelson and W. R. Scott, Jet Effects on the Base Drag of a Cylindrical "
                  "Afterbody With Extended Nozzles, NACA RM L58A27, 1958",
        "url": "https://ntrs.nasa.gov/citations/19930090053",
        "where": "Fig. 4(a), printed p. 17: a cold sonic jet at a total-pressure ratio of 2, on a "
                 "model held by a sting",
    },
    "bromm-odonnell-1954": {
        "report": "A. F. Bromm, Jr. and R. M. O'Donnell, Investigation at Supersonic Speeds of "
                  "the Effect of Jet Mach Number and Divergence Angle of the Nozzle Upon the "
                  "Pressure of the Base Annulus of a Body of Revolution, NACA RM L54I16, 1954",
        "url": "https://ntrs.nasa.gov/citations/19930088494",
        "where": "Fig. 4, printed pp. 15 to 17: cold jets of exit Mach number 2.5 to 3.5 from "
                 "conical nozzles 0.75 of the base across. Its straight nozzles read more "
                 "suction, inside this file's range. Fig. 3's sonic jets are drawn too small to "
                 "read here",
    },
    "reid-hastings-mil-hdbk-762": {
        "report": "MIL-HDBK-762(MI), Design of Aerodynamically Stabilized Free Rockets, 1990, "
                  "redrawing J. Reid and R. C. Hastings",
        "url": "https://archive.org/details/MILHDBK762DesignOfAerodynamicallyStabilizedFreeRockets",
        "where": "Fig. 5-146, p. 5-214: cold jets",
    },
    "ma-10f-cold": {
        "report": "P. R. Sulyma and M. M. Penny, Development of Base Pressure Similarity "
                  "Parameters for Application to Space Shuttle Launch Vehicle Power-On "
                  "Aerodynamic Testing, LMSC-HREC TR D568366 (NASA CR-150826), 1978",
        "url": "https://ntrs.nasa.gov/citations/19780025191",
        "where": "Table 2-3, printed pp. 2-16 to 2-30: every run of a single nozzle in this "
                 "set's range. Run 356 blows cold air through a 25° nozzle, 541 and 533 cold CF4 "
                 "through a 15° one. The report's third nozzle has an exit Mach number of 3.8, "
                 "past this set's range: its 20 runs at Mach 0.9 at 0.5 to 1.6 times the outside "
                 "pressure give a base drag of 0.025 to 0.25",
    },
    "fa-22-hot": {
        "report": "P. R. Sulyma and M. M. Penny, as above",
        "url": "https://ntrs.nasa.gov/citations/19780025191",
        "where": "Table 2-6, printed pp. 2-58 to 2-61: solid-propellant motors, chamber 5,400 to "
                 "6,020 °R, 15° nozzles whose exit stands aft of the base. The report counts run "
                 "14/7 as contaminated",
    },
}


def on_base(cp: float, ratio: float) -> float:
    """Base drag on the whole base from the pressure on the ring around an exit."""
    return round(-cp * (1 - ratio**2), 3)


def typed_jets() -> list[dict]:
    """The sets typed above: Cubbage's curves, then the other rigs'."""
    source = {
        "report": CUBBAGE,
        "url": "https://ntrs.nasa.gov/citations/19930089150",
        "kind": "read by eye from faired curves on the page enlarged, themselves a cross-plot",
    }
    uncertainty = "0.01, and 0.02 at Mach 1.0, where the curves are steep"
    limits = ("base_drag is -annulus_cp (1 - (d_j/d_b)²): one rim pressure on the annulus, nothing "
              "on the exit. " + CUBBAGE_LIMITS)

    def row(mach, ratio, exit_mach, exit_pressure, cp, off, **more):
        return {
            "mach": mach, "jet_to_base_diameter": ratio, "jet_exit_mach": exit_mach,
            "jet_exit_to_ambient_pressure": exit_pressure, **more, "annulus_cp": cp,
            "base_drag": on_base(cp, ratio), "reading_uncertainty": off,
        }

    def near(mach):
        return 0.02 if 0.95 < mach < 1.05 else 0.01

    sets = [
        {
            "id": "cubbage-1956-sonic-jet-curves",
            "source": {**source, "where": "Figs. 11(a) and 11(b), printed pp. 36 and 37 (PDF pp. 37 and "
                                          "38), jet total-pressure ratio 2, the 0° nozzles"},
            **CUBBAGE_SETUP,
            "base": "an annulus around a sonic nozzle blowing cold air, near 70 °F",
            "measurement_uncertainty": {"annulus_cp": None, "note": uncertainty},
            "limits": limits + ". The report's other nozzle angles read up to 0.04 less suction "
                      "at Mach 0.8 with an exit 0.65 of the base",
            "rows": [row(m, ratio, 1.0, 1.06, cp, near(m))
                     for ratio, curve in CUBBAGE_SONIC_CURVES.items() for m, cp in curve],
        },
        {
            "id": "cubbage-1956-mach-2-jet",
            "source": {**source, "where": "Fig. 11(c), printed p. 38 (PDF p. 39), jet total pressure 4, 6 "
                                          "and 8 times the outside air's"},
            **CUBBAGE_SETUP,
            "base": "an annulus around a Mach 2 nozzle blowing cold air, near 70 °F",
            "measurement_uncertainty": {"annulus_cp": None, "note": uncertainty},
            "limits": limits,
            "rows": [row(m, 0.75, 2.0, round(total / 7.824, 2), cp, near(m), nozzle_half_angle_deg=angle)
                     for (total, angle), curve in CUBBAGE_MACH_2.items() for m, cp in curve],
        },
    ]
    for name, rows in OTHER_JETS.items():
        sets.append({
            "id": name,
            "source": {**OTHER_SOURCES[name],
                       "kind": "read by eye for docs/research/power-on-base-drag.md and "
                               "transonic-jet-base.md"},
            "rows": [row(m, r, exit_mach, exit_pressure, cp, off)
                     for m, r, exit_mach, exit_pressure, cp, off in rows],
        })
    sets.append({
        "id": "bromm-odonnell-1954",
        "source": {**OTHER_SOURCES["bromm-odonnell-1954"], "kind": "read by eye"},
        "rows": [row(m, 0.75, exit_mach, exit_pressure, cp, 0.01, nozzle_half_angle_deg=angle)
                 for (m, angle, exit_mach), curve in BROMM.items()
                 for exit_pressure, cp in zip(BROMM_PRESSURES, curve)],
    })
    sets.append({
        "id": "reid-hastings-mil-hdbk-762",
        "source": {**OTHER_SOURCES["reid-hastings-mil-hdbk-762"], "kind": "read by eye"},
        "rows": [row(2.0, r, 2.0, exit_pressure, round((base - 1) / (0.7 * 2.0**2), 3), 0.004)
                 for r, curve in REID_HASTINGS.items()
                 for exit_pressure, base in zip(BROMM_PRESSURES, curve)],
    })
    for name, runs_ in LOCKHEED.items():
        rows = []
        for run, mach, base, exit_pressure, exit_mach, radius in runs_:
            ratio = round(2 * radius / LOCKHEED_BODY_DIAMETER_IN, 4)
            cp = round((base - 1) / (0.7 * mach**2), 3)
            rows.append({**row(mach, ratio, exit_mach, exit_pressure, cp, 0.0), "run": run,
                         "base_to_ambient_pressure": base})
        sets.append({"id": name, "source": {**OTHER_SOURCES[name], "kind": "tabulated"},
                     "rows": rows})
    return sets


def hart_body(fins: bool) -> dict:
    return {
        "body": "an ogive of fineness ratio 3.5 on a 5.00 in cylinder, 55.06 in long, fineness "
                "ratio 11 (Table I and Fig. 1, printed pp. 9 and 11)",
        "support": "none: free flight, coasting after its booster fell away",
        "boundary_layer": "not measured and not tripped; the report infers from the low forebody "
                          "drag that it was laminar over a significant part of the body at "
                          "subsonic speeds (printed p. 6)",
        "pressure_measured": "one orifice on the rim and one inside the opening, each taken to "
                             "act over its own area (caption of Fig. 8)",
        "fins": "four, 0.091 in thick with square trailing edges, swept 45° at the leading edge, "
                "root 8.38 in, tip 1.38 in; they end 0.24 in ahead of the base (printed p. 3, "
                "Fig. 1(c))" if fins else None,
        "reynolds": "15 to 45 million on the body's length (printed p. 2)",
    }


def checked(reading: dict | None, name: str, x: float, report) -> float:
    if reading is None:
        sys.exit(f"{name}: no reading at {x}")
    report(
        f"  {name} {x:.2f}: {reading['value']:.4f}, scatter {reading['scatter_px']:.2f} px, "
        f"{reading['clear']} of {reading['columns']} columns clear"
        + (", one-sided" if reading["one_sided"] else "")
    )
    return reading["value"]


def build(powers: Path, cubbage: Path, hart: Path, report) -> dict:
    for pdf in (powers, cubbage, hart):
        if not pdf.is_file():
            sys.exit(f"{pdf} not found")
    # Powers: the table as typed, against its own orifices.
    integrated = integrate_table_4a()
    for given, found in zip(TABLE_4A["base_drag"], integrated):
        report(f"  Table 4(a) C_Db {given:.4f}, from its orifices {found:.4f}")
    worst = max(abs(a - b) for a, b in zip(TABLE_4A["base_drag"], integrated))
    if worst > 0.0001:
        sys.exit("Table 4(a)'s orifices don't give its base drag: a typing error")

    # Hart, Fig. 8.
    ax = Axes(render(hart, 17), FRAMES["fig8"])
    report("RM L52E06 Fig. 8: " + ax.report())
    hart_rows = {}
    for name, seeds, span, last in (("A", HART_A, (0.675, 1.285), 1.25),
                                    ("C", HART_C, (0.675, 1.112), 1.10)):
        curve = track(ax, seeds, span)
        hart_rows[name] = [
            {
                "mach": m,
                "base_drag": round(checked(read_curve(ax, curve, m), name, m, report), 3),
                "reading_uncertainty": 0.004 if m in (0.95, 1.00) else 0.002,
            }
            for m in HART_MACH if m <= last
        ]

    # Cubbage, Fig. 11(a), no jet.
    ax = Axes(render(cubbage, 37), FRAMES["fig11"])
    report("RM L56C21 Fig. 11(a): " + ax.report())
    curve = track(ax, CUBBAGE_NO_JET, (0.59, 1.26))
    no_jet_rows = [
        {
            "mach": m,
            "base_drag": round(checked(read_curve(ax, curve, m), "no jet", m, report), 3),
            "reading_uncertainty": 0.002,
        }
        for m in CUBBAGE_MACH
    ]

    # Cubbage, Fig. 13, jet total-pressure ratio 2.
    jet_rows, no_jet_lines = [], []
    for mach, frame, page, seeds, level in CUBBAGE_JET:
        ax = Axes(render(cubbage, page), FRAMES[frame])
        report(f"RM L56C21 Fig. 13 at Mach {mach:.2f}: " + ax.report())
        for ratio, seed in zip(JET_RATIOS, seeds):
            r = read_diamond(ax, ratio, seed)
            report(
                f"  d_j/d_b {ratio}: {r['value']:.4f}, outline {r['outline']:.4f}, "
                f"d_j/d_b read {r['x_read']:.4f}"
            )
            if abs(r["value"] - r["outline"]) > 0.002 or abs(r["x_read"] - ratio) > 0.004:
                sys.exit(f"the diamond at d_j/d_b {ratio}, Mach {mach} fails its checks")
            cp = -round(r["value"], 3)
            jet_rows.append({
                "mach": mach,
                "jet_to_base_diameter": ratio,
                "annulus_cp": cp,
                "base_drag": round(-cp * (1 - ratio**2), 3),
                "reading_uncertainty": 0.002,
            })
        middle, scatter, count = read_level(ax, level)
        report(f"  no jet: {middle:.4f}, scatter {scatter:.4f} over {count} columns")
        no_jet_lines.append({"mach": mach, "annulus_cp": -round(middle, 3)})

    return {
        "title": "Measured base drag of cylinders with flat bases, power off and around a jet",
        "license": "NACA and NASA reports, and a US Army handbook for public release: works of the US "
                   "government or its contractors",
        "generator": "python3 validation/oracles/naca/flat_base_pressure.py TP-2638.pdf "
                     "RM-L56C21.pdf RM-L52E06.pdf",
        "definition": "base_drag is the base's pressure drag over q times the whole base area, "
                      "π d_b²/4; positive is drag. annulus_cp is (p_b - p_inf)/q; negative is "
                      "suction. reading_uncertainty is what reading the plot adds, in the "
                      "plotted coefficient; the measurement's own is stated for each set.",
        "sets": [
            {
                "id": "powers-1986-blunt",
                "source": {
                    "report": POWERS,
                    "url": "https://ntrs.nasa.gov/citations/19880004917",
                    "where": "Table 4(a), columns W011 to W014, printed p. 45 (PDF p. 46)",
                    "kind": "tabulated",
                },
                "body": "an ogive nose on a cylinder 20.32 cm (8.00 in) across, 218.8 cm "
                        "(86.1 in) long, fineness ratio 10.8; a ridge 0.48 cm high and 1.91 cm "
                        "wide runs along the top to the base (Table 1, printed p. 24)",
                "support": "a side strut, 17.8 cm chord at the body, its trailing edge 82.8 cm "
                           "(4.1 diameters) ahead of the base (printed p. 8); nothing behind "
                           "the base. Langley 7- by 10-foot high-speed tunnel",
                "boundary_layer": "tripped by 150-grit grains 3.6 cm behind the nose tip and "
                                  "taken as turbulent from the nose; thickness not given "
                                  "(printed p. 9)",
                "pressure_measured": "23 base orifices on four rows, integrated over the base "
                                     "(Table 2(d), printed p. 26; printed p. 10)",
                "base": "closed; all joints sealed against bleed (printed p. 8)",
                "base_opening_to_base_diameter": 0.0,
                "fins": None,
                "measurement_uncertainty": {
                    "base_drag": 0.006,
                    "note": "the report's standard deviation for a difference between two base "
                            "shapes (printed p. 11); it gives none for one base drag",
                },
                "limits": "the report's own theory has the strut lower the pressures ahead of "
                          "the base against the body alone (printed p. 21), which would raise "
                          "this drag by an amount it doesn't give. Blockage corrections are "
                          "stated for the force data only (printed p. 10). At an angle of attack "
                          "near 3.3° the drag is 0.026 to 0.037 higher (same table). The base "
                          "pressure isn't even around the base: at Mach 0.30 the four rows of "
                          "orifices, each integrated alone, give 0.129 to 0.178. The same "
                          "shape as an aircraft's fin cap in flight read 0.050 to 0.065 at Mach "
                          "0.69 to 0.70 (Table 3(a)), which the report puts down to the fin (printed "
                          "p. 13)",
                "rows": [
                    {
                        "mach": m,
                        "base_drag": c,
                        "alpha_deg": a,
                        "reynolds_length_millions": r,
                        "reading_uncertainty": 0.0,
                    }
                    for m, c, a, r in zip(TABLE_4A["mach"], TABLE_4A["base_drag"],
                                          TABLE_4A["alpha_deg"], TABLE_4A["reynolds_millions"])
                ],
            },
            {
                "id": "cubbage-1956-no-jet",
                "source": {
                    "report": CUBBAGE,
                    "url": "https://ntrs.nasa.gov/citations/19930089150",
                    "where": "Fig. 11(a), the curve for no jet flow in the first panel, printed "
                             "p. 36 (PDF p. 37)",
                    "kind": "read from a faired curve, itself a cross-plot of Fig. 7",
                },
                **CUBBAGE_SETUP,
                "base": "open: an annulus around a nozzle with no flow, its exit 0.65 of the "
                        "base diameter in this figure; the report draws one jet-off value for "
                        "every nozzle",
                "base_opening_to_base_diameter": 0.65,
                "measurement_uncertainty": {
                    "base_drag": None,
                    "note": "the report gives none",
                },
                "limits": "base_drag takes the one rim pressure to act on the whole base, "
                          "opening and all. " + CUBBAGE_LIMITS,
                "cross_check": "Fig. 7(a)'s own points for no jet flow, read by eye: 0.12, 0.14, "
                               "0.17, 0.22, 0.21 and 0.20 at Mach 0.6, 0.9, 1.0, 1.1, 1.2, 1.25",
                "rows": no_jet_rows,
            },
            {
                "id": "cubbage-1956-sonic-jet",
                "source": {
                    "report": CUBBAGE,
                    "url": "https://ntrs.nasa.gov/citations/19930089150",
                    "where": "Fig. 13(a), printed p. 43 (PDF p. 44), Mach 0.9; Fig. 13(b), "
                             "printed p. 44 (PDF p. 45), Mach 1.10",
                    "kind": "read from symbols, themselves a cross-plot of the curves of Fig. 7",
                },
                **CUBBAGE_SETUP,
                "base": "an annulus around a sonic nozzle blowing cold air, near 70 °F",
                "jet_total_pressure_ratio": 2.0,
                "jet_exit_to_ambient_pressure": 1.06,
                "jet_exit_note": "for a sonic exit and a ratio of specific heats of 1.4: about "
                                 "matched to the stream",
                "measurement_uncertainty": {
                    "annulus_cp": 0.010,
                    "note": "the report gives none; this is how far Fig. 13 stands from the "
                            "curves of Fig. 7 it was plotted from, read by eye",
                },
                "limits": "base_drag is -annulus_cp (1 - (d_j/d_b)²): one rim pressure on the "
                          "annulus, nothing on the exit. No point was measured at a pressure "
                          "ratio of 2 for d_j/d_b 0.25: Fig. 7(c)'s lowest is near 2.6 at Mach "
                          "0.9, where Fig. 13 extends the curve, and near 2.15 at Mach 1.10. For "
                          "0.45 at Mach 1.10 its curve dips to 0.40 between points near 1.6 and "
                          "2.5, against 0.41 here. The nozzle's inner angle differs from size to "
                          "size, and at a ratio of 2 moves the suction by up to 0.017 (Fig. 7(a) "
                          "and (b)). " + CUBBAGE_LIMITS,
                "no_jet": no_jet_lines,
                "rows": jet_rows,
            },
            {
                "id": "hart-1952-finless",
                "source": {
                    "report": HART,
                    "url": "https://ntrs.nasa.gov/citations/19930087048",
                    "where": "Fig. 8, configuration A (solid), printed p. 16 (PDF p. 17)",
                    "kind": "read from a faired curve",
                },
                **hart_body(fins=False),
                "base": "open: a rim around a 3 in hole into the hollow body (Fig. 1(b), printed "
                        "p. 11)",
                "base_opening_to_base_diameter": 0.6,
                "measurement_uncertainty": {
                    "base_drag_at_mach_0.8": 0.030,
                    "base_drag_at_mach_1.25": 0.013,
                    "mach": 0.01,
                    "note": "the report's maximum errors in the pressure coefficient, and its "
                            "probable error in Mach number (printed pp. 4 and 5)",
                },
                "limits": "one flight of one model. Its rim reads 0.176 and the inside of its "
                          "opening 0.122 at Mach 0.7 (Fig. 7), so one rim orifice reads 0.02 "
                          "above the whole base",
                "cross_check": "0.64 of Fig. 7's rim curve and 0.36 of its center curve, the "
                               "center partly by eye, come within 0.001 of these rows, and "
                               "within 0.004 at Mach 1.0",
                "rows": hart_rows["A"],
            },
            {
                "id": "hart-1952-four-fins",
                "source": {
                    "report": HART,
                    "url": "https://ntrs.nasa.gov/citations/19930087048",
                    "where": "Fig. 8, configuration C (dashed), printed p. 16 (PDF p. 17)",
                    "kind": "read from a faired curve",
                    "data_from": PECK,
                    "data_from_url": "https://ntrs.nasa.gov/citations/19930084618",
                },
                **hart_body(fins=True),
                "base": "open: a rim around the 2.9 in exit of a dummy rocket chamber (Peck's "
                        "configuration B, Fig. 1, printed p. 7, whose center pressure this is)",
                "base_opening_to_base_diameter": 0.58,
                "measurement_uncertainty": {
                    "base_drag_at_mach_0.8": 0.030,
                    "base_drag_at_mach_1.25": 0.013,
                    "mach": 0.01,
                    "note": "as for the finless model. Peck's two flights of one shape differed "
                            "by up to 0.06 at subsonic speeds (TN 3372, printed p. 3)",
                },
                "limits": "with the chamber closed off, the center of the same base read 0.145 "
                          "in place of 0.105 at Mach 0.8 (TN 3372, Fig. 12, printed p. 18, by "
                          "eye ±0.005), so a closed base would drag more. At Mach 0.95 and 1.0 "
                          "the curve is steep and near a gap in its dashes",
                "rows": hart_rows["C"],
            },
            *typed_jets(),
        ],
    }


def dump(value, indent: int = 0) -> str:
    """JSON with two-space indents, and each innermost object of a list on one line."""
    pad = "  " * (indent + 1)
    if isinstance(value, dict):
        body = [f"{pad}{json.dumps(k)}: {dump(v, indent + 1)}" for k, v in value.items()]
        return "{\n" + ",\n".join(body) + "\n" + "  " * indent + "}"
    if isinstance(value, list):
        flat = all(isinstance(v, dict)
                   and not any(isinstance(x, (dict, list)) for x in v.values()) for v in value)
        body = [
            pad + ("{ " + json.dumps(v, ensure_ascii=False)[1:-1] + " }" if flat
                   else dump(v, indent + 1))
            for v in value
        ]
        return "[\n" + ",\n".join(body) + "\n" + "  " * indent + "]"
    return json.dumps(value, ensure_ascii=False)


def main() -> None:
    ap = argparse.ArgumentParser(description="Read flat-base pressures from three reports.")
    ap.add_argument("powers", type=Path, help="NASA TP-2638")
    ap.add_argument("cubbage", type=Path, help="NACA RM L56C21")
    ap.add_argument("hart", type=Path, help="NACA RM L52E06")
    ap.add_argument("--report", action="store_true", help="print the readings' checks to stderr")
    args = ap.parse_args()

    def report(line: str) -> None:
        if args.report:
            print(line, file=sys.stderr)

    sys.stdout.reconfigure(encoding="utf-8")
    sys.stdout.write(dump(build(args.powers, args.cubbage, args.hart, report)) + "\n")


if __name__ == "__main__":
    main()
