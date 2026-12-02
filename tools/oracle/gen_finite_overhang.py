"""Generate finite plate fixtures with independent quadrature and polygon clipping."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
from typing import SupportsFloat

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")


def oracle(args: list[float]) -> SupportsFloat:
    """Integrate vertical intersection lengths at 60 digits, splitting at all corners."""
    p, w, h, g, left, right, va, ha = map(mp.mpf, args)
    v, t = mp.tan(va), mp.tan(ha)
    if not v:
        return mp.mpf(0)
    points = sorted({mp.mpf(0), w, *(max(0, min(w, edge - d * t))
                    for edge in (-left, w + right) for d in (0, p, g / v, (g + h) / v))})
    def height(x: object) -> object:
        lo, hi = (sorted([(-left - x) / t, (w + right - x) / t]) if t else [0, p])
        lo, hi = max(0, lo), min(p, hi)
        return max(0, min(h, h + g - lo * v) - max(0, h + g - hi * v))
    return mp.quad(height, points) / (w * h)


def route_x(args: list[float]) -> float:
    """Clip the projected parallelogram to four window half planes, then shoelace."""
    p, w, h, g, left, right, va, ha = args
    dx, dy = p * math.tan(ha), p * math.tan(va)
    poly = [np.array(q) for q in ((-left, h + g), (w + right, h + g),
                                 (w + right - dx, h + g - dy), (-left - dx, h + g - dy))]
    for axis, bound, sign in ((0, 0, 1), (0, w, -1), (1, 0, 1), (1, h, -1)):
        output = []
        for a, b in zip(poly, poly[1:] + poly[:1], strict=True):
            da, db = sign * (a[axis] - bound), sign * (b[axis] - bound)
            if da >= 0:
                output.append(a)
            if (da < 0) != (db < 0):
                output.append(a + da / (da - db) * (b - a))
        poly = output
    area = sum(a[0] * b[1] - a[1] * b[0]
               for a, b in zip(poly, poly[1:] + poly[:1], strict=True))
    return float(abs(area) / (2 * w * h))


def mirror(args: list[float], dtype: type) -> SupportsFloat:
    """Use target-type arithmetic in the exact Rust trapezoid operation order."""
    p, w, h, g, left, right, va, ha = map(dtype, args)
    zero, one, half = dtype(0), dtype(1), dtype(0.5)
    v, t = np.tan(va), abs(np.tan(ha))
    reach = p * v
    if reach <= g:
        return zero
    if t == zero:
        return min(one, max(zero, (reach - g) / h))
    span = w + (right if ha > zero else left)
    plateau = min(one, max(zero, (reach - g) / h))
    full = min(w, max(zero, span - min(p, (g + h) / v) * t))
    end = min(w, max(zero, span - g / v * t))
    def shaded(x: object) -> object:
        return min(one, max(zero, (min(p, (span - x) / t) * v - g) / h))
    return min(one, max(zero, full / w * plateau
                        + (end - full) / w * (shaded(full) * half + shaded(end) * half)))


def generate(dtype: type, date: str) -> None:
    """Write 30 geometric rows and ten invalid-input rows with measured bounds."""
    rows = []
    for case in range(30):
        scale = [1e-8, 1, 1e8][case % 3]
        args = [float(dtype(x * scale)) for x in
                (0.2 + case % 5, 2, 3, (case % 4) * 0.2, (case % 3) * 0.4, (case % 5) * 0.3)]
        args += [float(dtype([0, 0.1, 0.5, 1, 1.5][case % 5])),
                 float(dtype([-1.3, -0.4, 0, 0.2, 0.7, 1.3][case // 5]))]
        o, x, y = oracle(args), route_x(args), mirror(args, dtype)
        scale = abs(float(o)) or 1.0
        if abs(float(o) - x) > 1e-9 * scale:
            msg = f"O/X disagree: case {case}"
            raise ValueError(msg)
        error = float(abs(mp.mpf(float(y)) - o) / (float(np.finfo(dtype).eps) * scale))
        k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
        rows.append([f"c{case}", args, "-", float(o), scale, k, x])
    names = ["projection", "width", "height", "gap", "left", "right",
             "vertical_angle", "horizontal_angle"]
    for case, (index, value) in enumerate([*((i, -2 if i == 7 else -1) for i in range(8)),
                                         (6, float(dtype(math.pi / 2))), (7, float("nan"))]):
        args = [1, 2, 3, 0, 0, 0, 0.5, 0.2]
        args[index:] = [value] * (8 - index)
        rows.append([f"e{case}", args, f"InvalidInput:{names[index]}", "-", "-", "-", "-"])
    header = ("# generator: tools/oracle/gen_finite_overhang.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"date {date}; precision 60 digits; inputs {dtype.__name__}; O: |y-o|<=k*eps*scale; "
              "X: |y-x|<=k*eps*scale+|x-o|; scale=abs(o) or 1; "
              "k=pow2ceil(max(16,4*mirror_error/(eps*scale)))\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    lines = ["\t".join(map(str, ["finite_overhang_shade", "-", c, ",".join(map(repr, a)), 0, *r]))
             for c, a, *r in rows]
    name = "finite_overhang_f32.tsv" if dtype is np.float32 else "finite_overhang.tsv"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data" / name
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        options = parser.parse_args()
        for target in (np.float64, np.float32):
            generate(target, options.date)
