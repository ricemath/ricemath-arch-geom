"""Generate window shade fixtures by wall-plane geometry (shares no code with the crate).

Wall point (x, y) is shaded by the plate when the plate point at depth d = (gap - y) / tan(va)
lies over the plate x range after the shift x + d * tan(ha), and 0 <= d <= projection. A fin
at x = X shades the strip between X and X - projection * tan(ha), at every height.
"""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
NAMES = ["projection", "gap", "left", "right", "fin_projection", "window_width",
         "window_height", "spacing_x", "spacing_y", "columns", "rows",
         "vertical_angle", "horizontal_angle"]


def window_area(a: list, r: int, c: int) -> object:
    """Integrate the shaded height over the columns of window (r, c) at 60 digits."""
    p, gap, left, right, q, ww, wh, sx, sy, cols, _rows, va, ha = a
    p, gap, left, right, q, ww, wh, sx, sy, va, ha = map(mp.mpf, (p, gap, left, right, q, ww, wh,
                                                                  sx, sy, va, ha))
    v, t = mp.tan(va), mp.tan(ha)
    grid_w = cols * ww + (cols - 1) * sx
    x0 = c * (ww + sx)
    top = -r * (wh + sy)
    bottom = top - wh
    strips = [sorted([edge, edge - q * t]) for edge in (mp.mpf(0), grid_w)]

    def depth_range(x: object) -> tuple:
        if not v:
            return mp.mpf(0), mp.mpf(0)
        lo, hi = (gap - top) / v, (gap - bottom) / v
        lo, hi = max(lo, 0), min(hi, p)
        if t:
            ends = sorted([(-left - x) / t, (grid_w + right - x) / t])
            lo, hi = max(lo, ends[0]), min(hi, ends[1])
        return lo, hi

    def column(x: object) -> object:
        if any(s[0] <= x <= s[1] for s in strips):
            return wh
        lo, hi = depth_range(x)
        return max(0, hi - lo) * v

    points = {x0, x0 + ww}
    for s in strips:
        points.update(s)
    if v and t:
        for d in (0, p, (gap - top) / v, (gap - bottom) / v):
            points.update([-left - d * t, grid_w + right - d * t])
    points = sorted(min(max(x, x0), x0 + ww) for x in points)
    return mp.quad(column, points)


def side(a: tuple, b: tuple, point: tuple) -> float:
    """Return the signed side of point against the line a to b."""
    return (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])


def clip(subject: list, clipper: list) -> list:
    """Clip a polygon by a convex counter-clockwise polygon (Sutherland-Hodgman)."""
    for i, a in enumerate(clipper):
        b = clipper[(i + 1) % len(clipper)]
        out = []
        for j, s in enumerate(subject):
            e = subject[(j + 1) % len(subject)]
            ds, de = side(a, b, s), side(a, b, e)
            if ds >= 0:
                out.append(s)
            if (ds >= 0) != (de >= 0):
                k = ds / (ds - de)
                out.append((s[0] + k * (e[0] - s[0]), s[1] + k * (e[1] - s[1])))
        subject = out
        if not subject:
            break
    return subject


def area(poly: list) -> float:
    """Shoelace area of a polygon."""
    pairs = zip(poly, poly[1:] + poly[:1], strict=False)
    return abs(sum(p[0] * q[1] - p[1] * q[0] for p, q in pairs)) / 2


def route_x(a: list, r: int, c: int) -> float:
    """Union area by inclusion and exclusion of clipped convex polygons, in float64."""
    p, gap, left, right, q, ww, wh, sx, sy, cols, _rows, va, ha = a
    v, t = math.tan(va), math.tan(ha)
    grid_w = cols * ww + (cols - 1) * sx
    x0, top = c * (ww + sx), -r * (wh + sy)
    win = [(x0, top - wh), (x0 + ww, top - wh), (x0 + ww, top), (x0, top)]
    plate = [(-left - 0.0, gap), (grid_w + right, gap), (grid_w + right - p * t, gap - p * v),
             (-left - p * t, gap - p * v)]
    if t < 0:
        plate = plate[::-1] if area(plate) and plate[0][0] > plate[1][0] else plate
    shapes = [plate]
    for edge in (0.0, grid_w):
        lo, hi = sorted([edge, edge - q * t])
        shapes.append([(lo, top - wh), (hi, top - wh), (hi, top), (lo, top)])
    shapes = [ccw(s) for s in shapes]
    parts = [clip(s, win) for s in shapes]
    total = 0.0
    for mask in range(1, 8):
        chosen = [parts[i] for i in range(3) if mask >> i & 1]
        poly = chosen[0]
        for other in chosen[1:]:
            poly = clip(poly, other) if poly and other else []
        total += (-1) ** (len(chosen) + 1) * (area(poly) if len(poly) > 2 else 0.0)
    return total


def ccw(poly: list) -> list:
    """Return the polygon in counter-clockwise order."""
    signed = sum(p[0] * q[1] - p[1] * q[0] for p, q in zip(poly, poly[1:] + poly[:1], strict=False))
    return poly if signed >= 0 else poly[::-1]


def generate(dtype: type, date: str) -> None:
    """Write single window rows, grid rows and invalid-input rows."""
    rows = []
    for case in range(24):
        scale = [1e-4, 1, 1e4][case % 3]
        a = [float(dtype(v * scale)) for v in (0.3 + case % 4 * 0.4, (case % 3) * 0.15,
                                               (case % 5) * 0.2, (case % 2) * 0.5,
                                               [0, 0.2, 0.5, 1.2][case % 4], 1.0 + case % 3,
                                               1.5, 0, 0)]
        a += [1, 1, float(dtype([0, 0.2, 0.7, 1.0, 1.4][case % 5])),
              float(dtype([-1.2, -0.5, 0.3, 0.9, 0.0, 1.4][case // 4]))]
        add(rows, ("overhang_fins_shade", f"s{case}"), a, 1)
    for case in range(8):
        a = [0.9, 0.1 * (case % 3), 0.4, 0.3, [0, 0.3, 0.8, 2.0][case % 4], 1.0, 1.2, 0.35, 0.25,
             3, 2, 0.8, [-0.9, 0.6, 0.0, 1.1][case // 2]]
        a = [float(dtype(v)) for v in a]
        add(rows, ("window_grid_shade", f"g{case}"), a, int(a[9]) * int(a[10]))
    bad = [(0, 0.0), (1, -1.0), (2, -1.0), (3, float("nan")), (4, -1.0), (5, 0.0), (6, 0.0),
           (7, -1.0), (8, -1.0), (9, 0), (10, 0), (11, -0.1), (11, math.pi / 2), (12, 1.6)]
    for case, (i, value) in enumerate(bad):
        a = [1.0, 0.1, 0.2, 0.2, 0.3, 1.0, 1.0, 0.2, 0.2, 2, 2, 0.5, 0.2]
        a[i] = value
        err = f"InvalidInput:{NAMES[i]}"
        rows.append(["window_grid_shade", f"e{case}", a, 0, err, "-", "-", "-", "-"])
        if i not in (7, 8, 9, 10):
            rows.append(["overhang_fins_shade", f"e{case}", a, 0, err, "-", "-", "-", "-"])
    header = ("# generator: tools/oracle/gen_shade_window.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"date {date}; precision 60 digits; inputs {dtype.__name__}; O: |y-o|<=k*eps*scale; "
              "X: |y-x|<=k*eps*scale+|x-o|; scale=window area; k=256; args: projection, gap, "
              "left, right, fin_projection, width, height, spacing_x, spacing_y, columns, rows, "
              "vertical, horizontal; index = row*columns+column, last index = total area\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    lines = ["\t".join(map(str, [f, "-", c, ",".join(map(repr, a)), *r])) for f, c, a, *r in rows]
    name = "shade_window_f32.tsv" if dtype is np.float32 else "shade_window.tsv"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/rust" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


def add(rows: list, label: tuple, a: list, count: int) -> None:
    """Append the rows of every window (and the total for a grid) of one case."""
    function, case = label
    scale = a[5] * a[6]
    cols = int(a[9])
    total_o = total_x = 0.0
    for n in range(count):
        o, x = window_area(a, n // cols, n % cols), route_x(a, n // cols, n % cols)
        if abs(float(o) - x) > 1e-9 * scale:
            msg = f"O/X disagree: case {case} window {n}: {o} {x}"
            raise ValueError(msg)
        total_o, total_x = total_o + float(o), total_x + x
        if function == "overhang_fins_shade":
            a = [*a]
        rows.append([function, case, a, n, "-", float(o), scale, 256, x])
    if function == "window_grid_shade":
        rows.append([function, case, a, count, "-", total_o, scale * count, 256, total_x])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        options = parser.parse_args()
        for target in (np.float64, np.float32):
            generate(target, options.date)
