"""Generate corner roof fixtures; run with the approved oracle Python and --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]


def oracle(args: list[float]) -> tuple[list, list]:
    """Compute O from closed forms and S from a linear solve and unit normals."""
    h, a, b, corner = map(mp.mpf, args)
    s, c = mp.sin(corner), mp.cos(corner)
    ra, rb = h / a, h / b
    x = (rb + ra * c) / s
    plan = mp.hypot(x, ra)
    cross = mp.sqrt((a + b * c) ** 2 + (b * s) ** 2 + (a * b * s) ** 2)
    direct = [plan, mp.hypot(plan, h), h / plan, mp.atan2(ra, x),
              mp.atan2(cross, 1 - a * b * c)]
    sx, sy = mp.lu_solve(mp.matrix([[0, a], [b * s, -b * c]]), mp.matrix([h, h]))
    radius = mp.sqrt(sx * sx + sy * sy)
    na, nb = mp.matrix([0, -a, 1]), mp.matrix([-b * s, b * c, 1])
    cosine = mp.fdot(na / mp.norm(na), nb / mp.norm(nb))
    separate = [radius, mp.sqrt(sx * sx + sy * sy + h * h), h / radius,
                mp.acos(sx / radius), mp.acos(cosine)]
    return direct, separate


def mirror(args: list[float], dtype: type) -> list:
    """Mirror the documented operation order entirely in the target numpy type."""
    h, a, b, corner = map(dtype, args)
    ra, rb = h / a, h / b
    s, c = np.sin(corner), np.cos(corner)
    x = (rb + ra * c) / s
    plan = np.hypot(x, ra)
    product = a * b
    cross = np.hypot(np.hypot(a + b * c, b * s), product * s)
    return [plan, np.hypot(plan, h), h / plan, np.arctan2(ra, x),
            np.arctan2(cross, dtype(1) - product * c)]


def route_x(args: list[float]) -> list[float]:
    """Compute X with numpy linear algebra and a vector cross product in float64."""
    h, a, b, corner = args
    s, c = math.sin(corner), math.cos(corner)
    x, y = np.linalg.solve([[0, a], [b * s, -b * c]], [h, h])
    plan = np.linalg.norm([x, y])
    na, nb = np.array([0, -a, 1]), np.array([-b * s, b * c, 1])
    return [plan, np.linalg.norm([x, y, h]), h / plan, math.atan2(y, x),
            math.atan2(np.linalg.norm(np.cross(na, nb)), np.dot(na, nb))]


def generate(dtype: type, date: str) -> None:
    """Measure bounds and write eight five-field cases plus six error rows."""
    eps = float(np.finfo(dtype).eps)
    rows, largest = [], mp.mpf(0)
    angles = [math.pi * d / 180 for d in (30, 60, 90, 120, 135, 150)]
    angles += [1e-3, math.pi - 1e-3]
    for case, angle in enumerate(angles):
        args = [float(dtype(v)) for v in (2, 0.5, 0.5 if case % 2 else 0.75, angle)]
        direct, separate = oracle(args)
        rounded, xs = mirror(args, dtype), route_x(args)
        for index, (o, other, y, x) in enumerate(zip(direct, separate, rounded, xs, strict=True)):
            scale = abs(float(o)) or 1.0
            difference = abs(o - other) / scale
            largest = max(largest, difference)
            if difference > mp.mpf("1e-50"):
                msg = f"O/S disagreement in case {case}, field {index}"
                raise ValueError(msg)
            error = float(abs(mp.mpf(float(y)) - o) / (mp.mpf(eps) * scale))
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            rows.append(["hip_valley_at_corner", "-", f"c{case}",
                         ",".join(map(repr, args)), index, "-", float(o), scale, k, float(x)])
    errors = [([0, 1, 1, 1], "InvalidInput:rise"),
              ([1, 0, 1, 1], "InvalidInput:pitch_a"),
              ([1, 1, 0, 1], "InvalidInput:pitch_b"),
              ([1, 1, 1, 0], "InvalidInput:corner"),
              ([1, 1, 1, float(dtype(math.pi))], "InvalidInput:corner"),
              ([float(np.finfo(dtype).max), 0.25, 1, 1], "NotFinite")]
    for case, (args, error) in enumerate(errors):
        rows.append(["hip_valley_at_corner", "-", f"e{case}",
                     ",".join(map(repr, args)), 0, error, "-", "-", "-", "-"])
    header = [(f"# generator: tools/oracle/gen_roof_corner.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
              (f"# precision: 60 digits; inputs rounded to {dtype.__name__}; "
               f"O/S max {float(largest):.3e}"),
              "# check O: |y-o| <= k*eps*scale; scale=|o| (1 for zero).",
              "# k: smallest power of two >= max(16, 4*target mirror error/(eps*scale)).",
              "# check X: |y-x| <= k*eps*scale + |x-o|. Fields follow HipValley order.",
              "\t".join(COLUMNS)]
    name = "roof_corner.tsv" if dtype is np.float64 else "roof_corner_f32.tsv"
    path = ROOT / "tests" / "data" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(header + ["\t".join(map(str, r)) for r in rows]) + "\n",
                    encoding="utf-8")


def main() -> None:
    """Parse the explicit generation date and produce both type fixtures."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    mp.mp.dps = 60
    for dtype in (np.float64, np.float32):
        generate(dtype, options.date)


if __name__ == "__main__":
    main()
