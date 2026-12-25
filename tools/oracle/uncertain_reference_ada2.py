"""Reference derivatives of the shade and ramp functions at 50 digits (mpmath).

Written from the formulas in spec/ without reading the Rust derivatives. Writes
tests/data/uncertain_reference_ada2.tsv (same columns as uncertain_reference.tsv:
name, values, std_devs, value, std_dev, gradient). Points are inside the clamps.
"""
from __future__ import annotations

import importlib
import pathlib

mp = importlib.import_module("mpmath")
mp.mp.dps = 50

FUNCTIONS = {
    "resultant_slope": (
        2,
        lambda r, c: mp.sqrt(r * r + c * c),
        [(0.03, 0.04, 0.001, 0.002), (-0.08, 0.02, 0.003, 0.001)],
    ),
    "overhang_shade": (
        4,
        lambda p, g, h, va: (p * mp.tan(va) - g) / h,
        [(0.5, 0.1, 1.0, 0.8, 0.01, 0.01, 0.02, 0.01)],
    ),
    "overhang_projection": (
        4,
        lambda g, h, va, f: (g + f * h) / mp.tan(va),
        [(0.1, 1.0, 0.8, 0.5, 0.01, 0.02, 0.01, 0.05)],
    ),
    "fin_shade": (
        4,
        lambda p, g, w, a: (p * mp.fabs(mp.tan(a)) - g) / w,
        [(0.5, 0.1, 1.0, 0.8, 0.01, 0.01, 0.02, 0.01), (0.5, 0.1, 1.0, -0.8, 0.01, 0.01, 0.02, 0.01)],
    ),
}


def main() -> None:
    """Write the reference table."""
    rows = []
    for name, (n, f, points) in FUNCTIONS.items():
        for point in points:
            xs = [mp.mpf(v) for v in point[:n]]
            us = [mp.mpf(v) for v in point[n:]]
            grad = [mp.diff(f, xs, tuple(int(i == j) for j in range(n))) for i in range(n)]
            sd = mp.sqrt(sum((a * b) ** 2 for a, b in zip(grad, us, strict=True)))
            rows.append(
                "\t".join(
                    [
                        name,
                        ",".join(repr(v) for v in point[:n]),
                        ",".join(repr(v) for v in point[n:]),
                        mp.nstr(f(*xs), 30),
                        mp.nstr(sd, 30),
                        ",".join(mp.nstr(d, 30) for d in grad),
                    ]
                )
            )
    out = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference_ada2.tsv"
    out.write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
