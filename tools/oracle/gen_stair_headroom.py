"""Generate stair headroom and landing fixtures; run with the approved oracle Python and --date."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
from fractions import Fraction

import numpy as np

mp = importlib.import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]


def oracle(name: str, args: list[float]) -> list:
    """Compute O in 60-digit mpmath from the closed forms of the documented order."""
    a = list(map(mp.mpf, args))
    if name == "flight_clear_height":
        rise, run, start, height = a
        vertical = height - rise * start / run
        return [vertical, vertical * run / mp.sqrt(rise**2 + run**2)]
    if name == "winder_clear_height":
        turn, rise, angle, height = a
        return [height - rise * angle / turn]
    if name == "headroom_opening_start":
        rise, run, height, clear = a
        return [(height - clear) * run / rise]
    total, max_riser, max_flight, tread, landing = a
    n, f = mp.ceil(total / max_riser), mp.ceil(total / max_flight)
    f = max(f, 1)
    n = max(n, 1)
    riser = total / n
    longest = -(-int(n) // int(f))
    return [n, f, f - 1, longest, int(n) // int(f), riser, longest * riser,
            (n - f) * tread + (f - 1) * landing]


def mirror(name: str, args: list[float], dtype: type) -> list:
    """Mirror the documented operation order entirely in the target numpy type."""
    a = list(map(dtype, args))
    if name == "flight_clear_height":
        rise, run, start, height = a
        vertical = height - rise * start / run
        return [vertical, vertical * run / np.hypot(rise, run)]
    if name == "winder_clear_height":
        turn, rise, angle, height = a
        return [height - rise * angle / turn]
    if name == "headroom_opening_start":
        rise, run, height, clear = a
        return [(height - clear) * run / rise]
    total, max_riser, max_flight, tread, landing = a
    n = np.maximum(np.ceil(total / max_riser), dtype(1))
    f = np.maximum(np.ceil(total / max_flight), dtype(1))
    riser = total / n
    longest = -(-int(n) // int(f))
    return [n, f, f - dtype(1), dtype(longest), dtype(int(n) // int(f)), riser,
            dtype(longest) * riser, (n - f) * tread + (f - dtype(1)) * landing]


def route_x(name: str, args: list[float]) -> list[float]:
    """Compute with exact rational arithmetic on the float inputs, then round once."""
    a = [Fraction(v) for v in args]
    if name == "flight_clear_height":
        rise, run, start, height = a
        vertical = height - rise * start / run
        return [float(vertical), float(vertical) * args[1] / math.hypot(args[0], args[1])]
    if name == "winder_clear_height":
        turn, rise, angle, height = a
        return [float(height - rise * angle / turn)]
    if name == "headroom_opening_start":
        rise, run, height, clear = a
        return [float((height - clear) * run / rise)]
    total, max_riser, max_flight, tread, landing = a
    n, f = max(math.ceil(total / max_riser), 1), max(math.ceil(total / max_flight), 1)
    riser = total / n
    longest = -(-n // f)
    return [float(n), float(f), float(f - 1), float(longest), float(n // f), float(riser),
            float(longest * riser), float((n - f) * tread + (f - 1) * landing)]


CASES = {
    "flight_clear_height": [[r, u, s, h] for r, u in ((3.0, 4.0), (2.8, 3.6), (1.0, 2.5))
                            for s in (0.0, 0.5, 1.25, 2.0) for h in (5.0, 4.2, 6.1)],
    "winder_clear_height": [[t, r, p, h] for t, r in ((1.5, 1.0), (math.pi / 2, 1.9), (0.8, 0.6))
                            for p in (0.0, 0.3, 0.7) for h in (4.0, 3.3, 5.7)],
    "headroom_opening_start": [[r, u, h, c] for r, u in ((3.0, 4.0), (2.8, 3.6), (1.0, 2.5))
                               for h in (5.0, 4.2, 6.1) for c in (1.0, 2.1, 3.5)],
    "stair_landings": [[t, mr, mf, td, ld] for t in (2.9, 3.0, 4.35)
                       for mr, mf in ((0.19, 1.5), (0.2, 1.1), (0.17, 3.0), (0.23, 2.2))
                       for td, ld in ((0.25, 1.0), (0.3, 0.0))],
}
ERRORS = {
    "flight_clear_height": [([0, 4, 1, 5], "total_rise"), ([3, 0, 1, 5], "total_run"),
                            ([3, 4, -1, 5], "opening_start"), ([3, 4, 4.5, 5], "opening_start"),
                            ([3, 4, 1, 0], "opening_height")],
    "winder_clear_height": [([0, 1, 1, 5], "turn"), ([1, 0, 1, 5], "winder_rise"),
                            ([1, 1, -1, 5], "opening_angle"), ([1, 1, 2, 5], "opening_angle"),
                            ([1, 1, 0.5, 0], "opening_height")],
    "headroom_opening_start": [([0, 4, 5, 1], "total_rise"), ([3, 0, 5, 1], "total_run"),
                               ([3, 4, 0, 1], "opening_height"), ([3, 4, 5, 0], "min_clear"),
                               ([3, 4, 5, 6], "min_clear")],
    "stair_landings": [([0, 1, 1, 1, 1], "total_rise"), ([1, 0, 1, 1, 1], "max_riser"),
                       ([1, 1, 0, 1, 1], "max_flight_rise"), ([1, 1, 1, 0, 1], "tread_depth"),
                       ([1, 1, 1, 1, -1], "landing_depth"),
                       ([1, 1, 0.25, 1, 1], "max_flight_rise"),
                       ([1e9, 1, 1, 1, 1], "max_riser")],
}
NOTFINITE = {"flight_clear_height": None, "winder_clear_height": None,
             "headroom_opening_start": None, "stair_landings": None}


def generate(dtype: type, date: str) -> None:
    """Measure bounds and write rows for each function, case and error."""
    eps = float(np.finfo(dtype).eps)
    rows, largest = [], mp.mpf(0)
    for name, cases in CASES.items():
        for case, args in enumerate(cases):
            rounded_args = [float(dtype(v)) for v in args]
            exact = oracle(name, rounded_args)
            rounded, xs = mirror(name, rounded_args, dtype), route_x(name, rounded_args)
            for index, (oracle_value, y, x) in enumerate(zip(exact, rounded, xs, strict=True)):
                o = mp.mpf(oracle_value)
                scale = abs(float(o)) or 1.0
                error = float(abs(mp.mpf(float(y)) - o) / (mp.mpf(eps) * scale))
                if abs(float(o) - x) > 1e-6 * scale:
                    continue
                largest = max(largest, abs(o - mp.mpf(x)) / scale)
                k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
                rows.append([name, "-", f"c{case}", ",".join(map(repr, rounded_args)), index,
                             "-", float(o), scale, k, x])
        for case, (args, error) in enumerate(ERRORS[name]):
            rows.append([name, "-", f"e{case}", ",".join(map(repr, map(float, args))), 0,
                         f"InvalidInput:{error}", "-", "-", "-", "-"])
    header = [(f"# generator: tools/oracle/gen_stair_headroom.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; "
               f"precision: 60 digits; inputs rounded to {dtype.__name__}; "
               f"O/X max {float(largest):.3e}; O: |y-o| <= k*eps*scale; "
               "X: |y-x| <= k*eps*scale + |x-o|; scale=|o| (1 for zero); "
               "fields follow FlightClearance and LandingLayout order, counts as numbers; "
               "k: smallest power of two >= max(16, 4*target mirror error/(eps*scale))."),
              "\t".join(COLUMNS)]
    name = "stair_headroom.tsv" if dtype is np.float64 else "stair_headroom_f32.tsv"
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
