"""Generate rafter cut fixtures from plane normals and line directions (no crate code)."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
NAMES = ["backing_a", "backing_b", "side_cut_a", "side_cut_b"]


def cross(u: list, v: list) -> list:
    """Cross product."""
    return [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]


def dot(u: list, v: list) -> object:
    """Dot product."""
    return sum(a * b for a, b in zip(u, v, strict=True))


def acute(u: list, v: list, one: object, acos: object) -> object:
    """Angle between two lines, in [0, pi/2], from the cosine of unit vectors."""
    c = abs(dot(u, v)) / (dot(u, u) * dot(v, v)) ** 0.5
    return acos(min(one, c))


def angles(pa: object, pb: object, one: object, acos: object, zero: object) -> list:
    """Backing and side cut angles from the planes z=pa*y and z=pb*x by plane intersection."""
    na, nb = [zero, -pa, one], [-pb, zero, one]
    hip = cross(na, nb)  # the line where both planes meet
    flat = cross(hip, [zero, zero, one])  # horizontal square to the hip, in plan
    top = cross(hip, flat)  # normal of the unbacked top face
    jack_a = cross(na, cross([zero, zero, one], na))  # line of steepest slope in plane A
    jack_b = cross(nb, cross([zero, zero, one], nb))
    return [acute(top, na, one, acos), acute(top, nb, one, acos),
            acos(zero) - acute(jack_a, hip, one, acos), acos(zero) - acute(jack_b, hip, one, acos)]


def oracle(args: list[float]) -> list:
    """Return the four angles at 60 digits."""
    pa, pb = map(mp.mpf, args)
    return angles(pa, pb, mp.mpf(1), mp.acos, mp.mpf(0))


def route_x(args: list[float]) -> list:
    """Return the four angles in float64."""
    return [float(v) for v in angles(args[0], args[1], 1.0, math.acos, 0.0)]


def generate(dtype: type, date: str) -> None:
    """Write geometric rows (four indices each) and invalid-input rows."""
    rows = []
    pitches = [0.05, 0.3, 0.5, 0.75, 1.0, 1.7, 4.0, 12.0]
    for case in range(24):
        args = [float(dtype(pitches[case % 8])), float(dtype(pitches[(case * 3 + case // 8) % 8]))]
        o, x = oracle(args), route_x(args)
        for index, (ov, xv) in enumerate(zip(o, x, strict=True)):
            scale = max(abs(float(ov)), 1.0)
            if abs(float(ov) - xv) > 1e-9 * scale:
                msg = f"O/X disagree: case {case} index {index}"
                raise ValueError(msg)
            rows.append([f"c{case}", args, index, "-", float(ov), scale, 256, xv])
    for case, (args, name) in enumerate([([0.0, 1.0], "pitch_a"), ([-1.0, 1.0], "pitch_a"),
                                         ([float("nan"), 1.0], "pitch_a"), ([1.0, 0.0], "pitch_b"),
                                         ([1.0, float("inf")], "pitch_b")]):
        rows.append([f"e{case}", args, 0, f"InvalidInput:{name}", "-", "-", "-", "-"])
    header = ("# generator: tools/oracle/gen_rafter_cuts.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"date {date}; precision 60 digits; inputs {dtype.__name__}; O: |y-o|<=k*eps*scale; "
              "X: |y-x|<=k*eps*scale+|x-o|; scale=max(abs(o),1); k=256; "
              "index 0..3 = backing_a, backing_b, side_cut_a, side_cut_b\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    lines = ["\t".join(map(str, ["rafter_cuts", "-", c, ",".join(map(repr, a)), i, *r]))
             for c, a, i, *r in rows]
    name = "rafter_cuts_f32.tsv" if dtype is np.float32 else "rafter_cuts.tsv"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/rust" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        options = parser.parse_args()
        for target in (np.float64, np.float32):
            generate(target, options.date)
