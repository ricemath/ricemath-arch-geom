"""Fixture generator of grid_volume and truncated_prism_volume (spec/grid_volume.yaml).

Writes tests/data/grid_volume.tsv (f64) and tests/data/grid_volume_f32.tsv (f32) in the layout of
tests/fixtures/cases.tsv. Route O: mpmath at 60 digits of the stated formula. The tolerance
factor k: a numpy mirror of the stated operation order (PLAN.md D10). Route X: scipy
trapezoid along both axes for the grid, numpy for the prism. Run from the repository root:

    nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_grid_volume.py
        --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import trapezoid

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA = ROOT / "tests" / "data"
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
DPS = 60


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def weights(n: int) -> list[int]:
    """Return the four-point weights 1, 2, ..., 2, 1 of n points."""
    return [1 if i in (0, n - 1) else 2 for i in range(n)]


def grid_o(cols: int, dx: float, dy: float, datum: float, hs: list[float]) -> mp.mpf:
    """Route O: dx dy / 4 * sum of w (h - datum) at 60 digits."""
    rows = len(hs) // cols
    wc, wr = weights(cols), weights(rows)
    total = mp.mpf(0)
    for i in range(rows):
        for j in range(cols):
            total += wr[i] * wc[j] * (mp.mpf(hs[i * cols + j]) - mp.mpf(datum))
    return mp.mpf(dx) * mp.mpf(dy) / 4 * total


def prism_o(v: list[float], h: list[float]) -> mp.mpf:
    """Route O: |plan triangle area| (h1 + h2 + h3) / 3 at 60 digits."""
    m = [mp.mpf(a) for a in v]
    cross = (m[2] - m[0]) * (m[5] - m[1]) - (m[4] - m[0]) * (m[3] - m[1])
    return abs(cross) / 2 * (mp.mpf(h[0]) + mp.mpf(h[1]) + mp.mpf(h[2])) / 3


def grid_mirror(f: type, cols: int, spacing: tuple[float, float], datum: float,
                hs: list[float]) -> float | None:
    """Mirror of the stated order in the float type f; None when not finite."""
    dx, dy = spacing
    rows = len(hs) // cols
    wc, wr = weights(cols), weights(rows)
    total = f(0)
    for i in range(rows):
        s = f(0)
        for j in range(cols):
            s = s + f(wc[j]) * (f(hs[i * cols + j]) - f(datum))
        total = total + f(wr[i]) * s
    v = total * ((f(dx) * f(dy)) * f(0.25))
    return float(v) if np.isfinite(v) else None


def prism_mirror(f: type, v: list[float], h: list[float]) -> float | None:
    """Mirror of the stated order; None when not finite."""
    x1, y1, x2, y2, x3, y3 = (f(a) for a in v)
    area = abs((x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)) * f(0.5)
    out = area * (f(h[0]) + f(h[1]) + f(h[2])) / f(3)
    return float(out) if np.isfinite(out) else None


class Writer:
    """Collects the rows of one file."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.eps = float(np.finfo(dtype).eps)
        self.big = float(np.finfo(dtype).max)
        self.rows: list[list[str]] = []
        self.worst = 0.0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def rl(self, vs: list[float]) -> list[float]:
        """Round a list of inputs to the type."""
        return [self.r(v) for v in vs]

    def value(self, function: str, case: str, args: list[float],
              routes: tuple[mp.mpf, float | None, float]) -> None:
        """Add a value row, or a NotFinite row when the oracle overflows the type."""
        o, y, x = routes
        of = float(o) if abs(o) < mp.mpf(10) ** 300 else math.inf
        if abs(of) > self.big:
            if y is not None:
                msg = f"mirror finite but oracle not: {function} {case}"
                raise ValueError(msg)
            self.error(function, case, args, "NotFinite")
            return
        if y is None:
            msg = f"mirror not finite: {function} {case}"
            raise ValueError(msg)
        scale = abs(of) if of != 0 else 1.0
        err = abs(y - of) / (self.eps * scale)
        self.worst = max(self.worst, err)
        k = max(16.0, pow2ceil(4 * err)) if err > 0 else 16.0
        xv = "-"
        if abs(x - of) <= 1e-6 * (scale + abs(of)):
            xv = text(x)
        else:
            self.x_dropped += 1
        self.rows.append([function, "-", case, ",".join(text(a) for a in args), "0", "-",
                          text(of), text(scale), text(k), xv])

    def error(self, function: str, case: str, args: list[float], name: str) -> None:
        """Add one error row."""
        self.rows.append([function, "-", case, ",".join(text(a) for a in args), "0", name,
                          "nan", "nan", "nan", "-"])

    def grid(self, case: str, cols: int, spacing: tuple[float, float], datum: float,
             hs: list[float]) -> None:
        """Add a grid_volume value row; the inputs are rounded to the type."""
        dx, dy = spacing
        dx, dy, datum = self.r(dx), self.r(dy), self.r(datum)
        hs = self.rl(hs)
        args = [float(cols), dx, dy, datum, *hs]
        o = grid_o(cols, dx, dy, datum, hs)
        y = grid_mirror(self.dtype, cols, (dx, dy), datum, hs)
        z = np.array(hs, dtype=np.float64).reshape(-1, cols) - datum
        x = float(trapezoid(trapezoid(z, dx=dx, axis=1), dx=dy))
        self.value("grid_volume", case, args, (o, y, x))

    def prism(self, case: str, v: list[float], h: list[float]) -> None:
        """Add a truncated_prism_volume value row; the inputs are rounded to the type."""
        v, h = self.rl(v), self.rl(h)
        p = np.array(v, dtype=np.float64).reshape(3, 2)
        cross = np.cross(np.append(p[1] - p[0], 0.0), np.append(p[2] - p[0], 0.0))[2]
        x = float(abs(cross) / 2 * (sum(h) / 3))
        self.value("truncated_prism_volume", case, [*v, *h],
                   (prism_o(v, h), prism_mirror(self.dtype, v, h), x))


def gen(w: Writer) -> None:
    """Add every row to the writer."""
    rng = np.random.default_rng(20261201)
    w.grid("two_by_two", 2, (1.5, 2.5), 0.5, [1.0, 2.0, 3.0, 4.5])
    plane = [0.25 + 0.5 * (j * 0.5) - 0.75 * (i * 0.25) for i in range(4) for j in range(5)]
    w.grid("plane", 5, (0.5, 0.25), 0.0, plane)
    w.grid("plane_tilted_datum", 5, (0.5, 0.25), -3.0, plane)
    w.grid("random_6x9", 9, (1.25, 0.75), 4.0, [float(v) for v in rng.uniform(0.0, 9.0, 54)])
    w.grid("cut_and_fill", 4, (2.0, 2.0), 5.0,
           [3.0, 6.0, 7.0, 4.0, 5.5, 4.0, 6.5, 8.0, 2.0, 3.5, 9.0, 5.25])
    para = [(0.5 * j) ** 2 + (0.5 * i) ** 2 for i in range(20) for j in range(20)]
    w.grid("paraboloid_20x20", 20, (0.5, 0.5), 0.0, para)
    w.grid("far_from_datum", 3, (3.0, 4.0), -1000.0, [1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5])
    w.grid("f32_overflow", 3, (2.0, 2.0), 0.0, [3e38] * 9)
    tri = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0]
    w.prism("unit_triangle", tri, [1.0, 2.0, 3.0])
    w.prism("constant_height", [0.0, 0.0, 4.0, 0.0, 0.0, 3.0], [2.5, 2.5, 2.5])
    w.prism("general", [0.5, 1.25, 4.75, 0.5, 2.0, 6.5], [1.5, -0.5, 3.25])
    w.prism("clockwise", [0.0, 0.0, 0.0, 1.0, 1.0, 0.0], [1.0, 2.0, 3.0])
    w.prism("negative_heights", [1.0, 1.0, 5.0, 2.0, 3.0, 7.0], [-1.0, -2.5, -4.0])
    w.prism("f32_overflow", [0.0, 0.0, 2e20, 0.0, 0.0, 2e20], [1e10, 2e10, 3e10])
    nan, inf = math.nan, math.inf
    good = [1.0, 2.0, 3.0, 4.0]
    w.error("grid_volume", "heights_nan", [2.0, 1.0, 1.0, 0.0, 1.0, nan, 3.0, 4.0],
            "InvalidInput:heights")
    w.error("grid_volume", "heights_one_row", [2.0, 1.0, 1.0, 0.0, 1.0, 2.0],
            "InvalidInput:heights")
    w.error("grid_volume", "heights_ragged", [2.0, 1.0, 1.0, 0.0, 1.0, 2.0, 3.0],
            "InvalidInput:heights")
    w.error("grid_volume", "columns_one", [1.0, 1.0, 1.0, 0.0, *good], "InvalidInput:columns")
    w.error("grid_volume", "dx_zero", [2.0, 0.0, 1.0, 0.0, *good], "InvalidInput:dx")
    w.error("grid_volume", "dy_negative", [2.0, 1.0, -1.0, 0.0, *good], "InvalidInput:dy")
    w.error("grid_volume", "datum_inf", [2.0, 1.0, 1.0, inf, *good], "InvalidInput:datum")
    w.error("truncated_prism_volume", "zero_area", [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 1.0, 2.0, 3.0],
            "InvalidInput:vertices")


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    head = [
        (f"# generator: tools/oracle/gen_grid_volume.py {VERSION}; "
         f"python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        (f"# file: {name} values of grid_volume and truncated_prism_volume; {len(w.rows)} rows; "
         f"inputs rounded to {name}"),
        ("# columns: as tests/fixtures/cases.tsv. args of grid_volume: columns,dx,dy,datum,"
         "heights (row by row); args of truncated_prism_volume: x1,y1,x2,y2,x3,y3,h1,h2,h3."),
        (f"# error: '-' or the Error variant. o: route O, mpmath {mp.__version__} at {DPS} "
         "digits, as the nearest float64. scale: |o| (1 for 0)."),
        ("# check: |y - o| <= k * eps * scale. k: the smallest power of two >= 4 * (error of the "
         "numpy mirror of the stated order, in units of eps * scale), at least 16."),
        ("# x (route X): scipy trapezoid along both axes (grid), numpy (prism); check "
         "|y - x| <= k * eps * scale + |x - o|; '-': dropped (|x - o| > 1e-6 of scale + |o|)"),
        f"# largest error of the float mirror (eps * scale): {w.worst:.2f}",
        f"# x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    mp.mp.dps = DPS
    DATA.mkdir(parents=True, exist_ok=True)
    for dtype, fname in [(np.float64, "grid_volume.tsv"), (np.float32, "grid_volume_f32.tsv")]:
        w = Writer(dtype)
        with np.errstate(all="ignore"):
            gen(w)
        write_file(w, DATA / fname, args.date)
        print(f"{fname}: {len(w.rows)} rows; x dropped {w.x_dropped}")


if __name__ == "__main__":
    main()
