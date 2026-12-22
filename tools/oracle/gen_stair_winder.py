"""Generate winder tread fixtures; run with the approved oracle Python and --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
NAME = "winder_tread"


def oracle(args: list[float]) -> list:
    """Compute O in 60-digit mpmath: widths of a wedge cut at three distances, and its area."""
    angle, inner, width, walk = map(mp.mpf, args)
    t = mp.tan(angle / 2)
    return [2 * inner * t, 2 * (inner + walk) * t, 2 * (inner + width) * t,
            t * width * (2 * inner + width)]


def mirror(args: list[float], dtype: type) -> list:
    """Mirror the documented operation order entirely in the target numpy type."""
    angle, inner, width, walk = map(dtype, args)
    t = np.tan(angle * dtype(0.5))
    two = dtype(2)
    return [two * inner * t, two * (inner + walk) * t, two * (inner + width) * t,
            t * width * (two * inner + width)]


def route_x(args: list[float]) -> list[float]:
    """Cut the wedge by coordinates: edge points at the half angle, shoelace area of the trapezoid."""
    angle, inner, width, walk = args
    ex, ey = math.cos(angle / 2), math.sin(angle / 2)

    def half(d: float) -> float:
        return (d / ex) * ey

    near, mid, far = half(inner), half(inner + walk), half(inner + width)
    poly = [(inner, -near), (inner + width, -far), (inner + width, far), (inner, near)]
    area = 0.0
    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1], strict=True):
        area += x0 * y1 - x1 * y0
    return [2 * near, 2 * mid, 2 * far, abs(area) / 2]


def generate(dtype: type, date: str) -> None:
    """Measure bounds and write rows for each case and the error rows."""
    eps = float(np.finfo(dtype).eps)
    rows, largest = [], mp.mpf(0)
    cases = []
    for angle in (0.2, 0.5, math.pi / 6, math.pi / 4, math.pi / 3, 1.2, math.pi / 2, 2.0, 2.5):
        for inner, width, walk in ((0.1, 0.9, 0.45), (0.0, 1.0, 0.5), (0.3, 1.2, 0.6),
                                   (1.0, 3.0, 1.5), (0.05, 0.8, 0.8), (2.0, 0.7, 0.0)):
            cases.append([angle, inner, width, walk])
    for case, args in enumerate(cases):
        rounded_args = [float(dtype(v)) for v in args]
        exact = oracle(rounded_args)
        rounded, xs = mirror(rounded_args, dtype), route_x(rounded_args)
        for index, (oracle_value, y, x) in enumerate(zip(exact, rounded, xs, strict=True)):
            o = mp.mpf(oracle_value)
            scale = abs(float(o)) or 1.0
            error = float(abs(mp.mpf(float(y)) - o) / (mp.mpf(eps) * scale))
            if abs(float(o) - x) > 1e-6 * scale:
                continue
            largest = max(largest, abs(o - mp.mpf(x)) / scale)
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            rows.append([NAME, "-", f"c{case}", ",".join(map(repr, rounded_args)), index, "-",
                         float(o), scale, k, x])
    errors = [([0, 1, 1, 0.5], "InvalidInput:angle"),
              ([3.2, 1, 1, 0.5], "InvalidInput:angle"),
              ([1, -1, 1, 0.5], "InvalidInput:inner_distance"),
              ([1, 1, 0, 0.5], "InvalidInput:stair_width"),
              ([1, 1, 1, -0.5], "InvalidInput:walkline_distance"),
              ([1, 1, 1, 1.5], "InvalidInput:walkline_distance"),
              ([3.1, 1, float(np.finfo(dtype).max), 1], "NotFinite")]
    for case, (args, error) in enumerate(errors):
        rows.append([NAME, "-", f"e{case}", ",".join(map(repr, args)), 0, error,
                     "-", "-", "-", "-"])
    header = [(f"# generator: tools/oracle/gen_stair_winder.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; "
               f"precision: 60 digits; inputs rounded to {dtype.__name__}; "
               f"O/X max {float(largest):.3e}; O: |y-o| <= k*eps*scale; "
               "X: |y-x| <= k*eps*scale + |x-o|; scale=|o| (1 for zero); "
               "fields follow WinderTread order; k: smallest power of two >= "
               "max(16, 4*target mirror error/(eps*scale))."),
              "\t".join(COLUMNS)]
    name = "stair_winder.tsv" if dtype is np.float64 else "stair_winder_f32.tsv"
    path = ROOT / "tests" / "data" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(header + ["\t".join(map(str, r)) for r in rows]) + "\n",
                    encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, options.date)
