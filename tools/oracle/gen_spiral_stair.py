"""Generate spiral stair fixtures; run with the approved oracle Python and --date YYYY-MM-DD."""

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
CHORDS = 10**4


def oracle(args: list[float]) -> list:
    """Compute O in 60-digit mpmath from the closed forms of the documented order."""
    total, max_riser, turn, radius = map(mp.mpf, args)
    n = mp.ceil(total / max_riser)
    riser = total / n
    treads = n - 1
    tread_angle = turn / treads
    walk = radius * tread_angle
    return [n, riser, treads, tread_angle, walk, mp.atan2(riser, walk),
            riser * (2 * mp.pi / tread_angle)]


def mirror(args: list[float], dtype: type) -> list:
    """Mirror the documented operation order entirely in the target numpy type."""
    total, max_riser, turn, radius = map(dtype, args)
    n = np.maximum(np.ceil(total / max_riser), dtype(1))
    riser = total / n
    treads = n - dtype(1)
    tread_angle = turn / treads
    walk = radius * tread_angle
    return [n, riser, treads, tread_angle, walk, np.arctan2(riser, walk),
            riser * (dtype(2) * dtype(np.pi) / tread_angle)]


def route_x(args: list[float]) -> list[float]:
    """Walk the walkline with 10^4 chords per tread and step the height of one turn."""
    total, max_riser, turn, radius = args
    n = max(math.ceil(total / max_riser), 1)
    riser = total / n
    treads = n - 1
    tread_angle = turn / treads
    step = tread_angle / CHORDS
    walk = sum(2 * radius * math.sin(step / 2) for _ in range(CHORDS))
    height, turned = 0.0, 0.0
    while turned + tread_angle <= 2 * math.pi:
        height += riser
        turned += tread_angle
    height += riser * (2 * math.pi - turned) / tread_angle
    return [float(n), riser, float(treads), tread_angle, walk, math.atan2(riser, walk), height]


def generate(dtype: type, date: str) -> None:
    """Measure bounds and write rows for each case and six error rows."""
    eps = float(np.finfo(dtype).eps)
    rows, largest = [], mp.mpf(0)
    turns = [math.pi / 2, math.pi, 3 * math.pi / 2, 2 * math.pi, 3 * math.pi, 4 * math.pi]
    cases = []
    for turn in turns:
        for total, max_riser, radius in ((3.0, 1.0, 1.0), (2.5, 0.75, 0.5), (4.0, 0.5, 2.0)):
            cases.append([total, max_riser, turn, radius])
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
            rows.append(["spiral_stair_layout", "-", f"c{case}",
                         ",".join(map(repr, rounded_args)), index, "-", float(o), scale, k, x])
    errors = [([0, 1, 1, 1], "InvalidInput:total_rise"),
              ([1, 0, 1, 1], "InvalidInput:max_riser"),
              ([1, 1, 0, 1], "InvalidInput:turn"),
              ([1, 1, 1, 0], "InvalidInput:walkline_radius"),
              ([1, 2, 1, 1], "InvalidInput:max_riser"),
              ([1, 0.5, float(np.finfo(dtype).max), 2], "NotFinite")]
    for case, (args, error) in enumerate(errors):
        rows.append(["spiral_stair_layout", "-", f"e{case}",
                     ",".join(map(repr, args)), 0, error, "-", "-", "-", "-"])
    header = [(f"# generator: tools/oracle/gen_spiral_stair.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; "
               f"precision: 60 digits; inputs rounded to {dtype.__name__}; "
               f"O/X max {float(largest):.3e}; O: |y-o| <= k*eps*scale; "
               "X: |y-x| <= k*eps*scale + |x-o|; scale=|o| (1 for zero); "
               "fields follow SpiralStairLayout order; k: smallest power of two >= "
               "max(16, 4*target mirror error/(eps*scale))."),
              "\t".join(COLUMNS)]
    name = "spiral_stair.tsv" if dtype is np.float64 else "spiral_stair_f32.tsv"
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
