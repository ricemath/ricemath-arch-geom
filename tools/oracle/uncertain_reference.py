"""Reference derivatives of the pitch functions at 50 digits (mpmath, numerical differentiation).

Written from the formulas in spec/ without reading the Rust derivatives. Writes
tests/data/uncertain_reference.tsv: name, values, std_devs, value, std_dev, gradient.
"""
from __future__ import annotations

import importlib
import pathlib

mp = importlib.import_module("mpmath")
mp.mp.dps = 50

FUNCTIONS = {
    "pitch_angle": (2, mp.atan2, [(1.0, 2.0, 0.01, 0.02), (3.5, 0.75, 0.1, 0.05)]),
    "slope_factor": (1, lambda p: mp.sqrt(1 + p * p), [(0.5, 0.01), (1.75, 0.2)]),
    "rafter_length": (
        2,
        lambda run, p: run * mp.sqrt(1 + p * p),
        [(12.0, 0.75, 0.1, 0.01), (4.5, 2.0, 0.02, 0.1)],
    ),
    "prismoidal_volume": (
        4,
        lambda a1, am, a2, length: (a1 + 4 * am + a2) * length / 6,
        [(4.0, 5.0, 6.0, 3.0, 0.1, 0.2, 0.1, 0.05)],
    ),
    "average_end_area_volume": (
        3,
        lambda a1, a2, length: (a1 + a2) * length / 2,
        [(4.0, 6.0, 3.0, 0.1, 0.2, 0.05)],
    ),
    "frustum_volume": (
        3,
        lambda a1, a2, h: (a1 + a2 + mp.sqrt(a1 * a2)) * h / 3,
        [(4.0, 9.0, 3.0, 0.1, 0.2, 0.05)],
    ),
    "cone_frustum_volume": (
        3,
        lambda r1, r2, h: mp.pi * h * (r1 * r1 + r1 * r2 + r2 * r2) / 3,
        [(1.0, 2.0, 3.0, 0.01, 0.02, 0.05)],
    ),
    "spherical_cap_volume": (
        2,
        lambda r, h: mp.pi * h * h * (3 * r - h) / 3,
        [(2.0, 1.5, 0.02, 0.01)],
    ),
    "truncated_prism_volume": (
        9,
        lambda x1, y1, x2, y2, x3, y3, h1, h2, h3: abs(
            (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
        )
        * (h1 + h2 + h3)
        / 6,
        [
            (0.5, 0.25, 4.0, 0.5, 1.0, 3.0, 1.0, 2.0, 3.5)
            + (0.01, 0.02, 0.01, 0.03, 0.02, 0.01, 0.05, 0.04, 0.06),
            (0.5, 0.25, 1.0, 3.0, 4.0, 0.5, 1.0, 2.0, 3.5)
            + (0.01, 0.02, 0.01, 0.03, 0.02, 0.01, 0.05, 0.04, 0.06),
        ],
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
    out = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
    out.write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
