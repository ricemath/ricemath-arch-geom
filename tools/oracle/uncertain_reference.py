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
    "pitch_angle": (2, lambda rise, run: mp.atan2(rise, run), [(1.0, 2.0, 0.01, 0.02), (3.5, 0.75, 0.1, 0.05)]),
    "slope_factor": (1, lambda p: mp.sqrt(1 + p * p), [(0.5, 0.01), (1.75, 0.2)]),
    "rafter_length": (
        2,
        lambda run, p: run * mp.sqrt(1 + p * p),
        [(12.0, 0.75, 0.1, 0.01), (4.5, 2.0, 0.02, 0.1)],
    ),
}


def main() -> None:
    rows = []
    for name, (n, f, points) in FUNCTIONS.items():
        for point in points:
            xs = [mp.mpf(v) for v in point[:n]]
            us = [mp.mpf(v) for v in point[n:]]
            grad = []
            for i in range(n):

                def g(t, i=i):
                    ys = list(xs)
                    ys[i] = t
                    return f(*ys)

                grad.append(mp.diff(g, xs[i]))
            sd = mp.sqrt(sum((a * b) ** 2 for a, b in zip(grad, us)))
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
