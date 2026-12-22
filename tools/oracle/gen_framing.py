"""Generate hip roof framing fixtures from exact rational positions (no crate code)."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
from fractions import Fraction

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
KIND = {"common": 0, "hip": 1, "jack": 2}


def positions(length: Fraction, width: Fraction, spacing: Fraction) -> tuple[int, int]:
    """Count the common x positions and the jack steps with exact rational arithmetic."""
    half, commons, jacks, k = width / 2, 0, 0, 0
    while k * spacing <= length - half:
        x = k * spacing
        if abs(x - half) < width / 10**4 or abs(x - (length - half)) < width / 10**4:
            msg = "tie between a position and a boundary"
            raise ValueError(msg)
        commons += x >= half
        jacks += 0 < x < half
        k += 1
    return commons, jacks


def oracle(args: list[float]) -> list:
    """Return [n, (kind, count, length) ...] with lengths at 60 digits."""
    _length, width, pitch, spacing = map(mp.mpf, args)
    commons, jacks = positions(*(Fraction(a) for a in (args[0], args[1], args[3])))
    slope, half = mp.sqrt(1 + pitch**2), width / 2
    hip = mp.sqrt((half * mp.sqrt(2)) ** 2 + (pitch * half) ** 2)
    out = [2 + jacks, KIND["common"], 2 * commons, half * slope, KIND["hip"], 4, hip]
    for k in range(1, jacks + 1):
        out += [KIND["jack"], 8, k * spacing * slope]
    return out


def route_x(args: list[float]) -> list:
    """Return the same list in float64 with floor and ceil counting."""
    length, width, pitch, spacing = args
    half, slope = width / 2, math.hypot(1.0, pitch)
    first = math.ceil(half / spacing)
    last = math.floor((length - half) / spacing)
    jacks = first - 1
    out = [2 + jacks, 0, 2 * max(0, last - first + 1), half * slope,
           1, 4, math.hypot(half * math.sqrt(2), pitch * half)]
    for k in range(1, jacks + 1):
        out += [2, 8, k * spacing * slope]
    return out


def generate(dtype: type, date: str) -> None:
    """Write geometric rows and invalid-input rows."""
    rows = []
    shapes = [(10.0, 6.0), (7.3, 7.3), (12.0, 5.0), (9.1, 8.2), (20.0, 4.0), (6.4, 3.1)]
    for case in range(12):
        scale = [1.0, 1.0, 1e3, 1e-3][case % 4]
        base, narrow = shapes[case % 6]
        spacing = [0.4, 0.55, 0.61, 0.8, 1.3, 1.9][(case * 5) % 6]
        pitch = [0.25, 0.75, 1.5][case % 3]
        args = [float(dtype(v * scale)) for v in (base, narrow, pitch, spacing)]
        try:
            o = oracle(args)
        except ValueError:
            args[3] = float(dtype(args[3] * 1.07))
            o = oracle(args)
        x = route_x(args)
        for index, (ov, xv) in enumerate(zip(o, x, strict=True)):
            sc = abs(float(ov)) or 1.0
            if abs(float(ov) - xv) > 1e-9 * sc:
                msg = f"O/X disagree: case {case} index {index}"
                raise ValueError(msg)
            rows.append([f"c{case}", args, index, "-", float(ov), sc, 256, xv])
    names = ["length", "width", "pitch", "spacing"]
    bad = [(0, 0.0), (0, -1.0), (1, 0.0), (1, 99.0), (2, 0.0), (2, float("nan")),
           (3, 0.0), (3, float("inf")), (3, 1e-9)]
    for case, (i, value) in enumerate(bad):
        args = [10.0, 6.0, 0.75, 2.0]
        args[i] = value
        rows.append([f"e{case}", args, 0, f"InvalidInput:{names[i]}", "-", "-", "-", "-"])
    header = ("# generator: tools/oracle/gen_framing.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"date {date}; precision 60 digits; inputs {dtype.__name__}; O: |y-o|<=k*eps*scale; "
              "X: |y-x|<=k*eps*scale+|x-o|; scale=abs(o) or 1; k=256; index 0 = group count, "
              "then (kind, count, length) per group; kind 0 common, 1 hip, 2 jack\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    lines = ["\t".join(map(str, ["hip_roof_framing", "-", c, ",".join(map(repr, a)), i, *r]))
             for c, a, i, *r in rows]
    name = "framing_f32.tsv" if dtype is np.float32 else "framing.tsv"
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
