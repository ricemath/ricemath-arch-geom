"""Generate polygon-hole fixtures from independent O, X and typed local sums."""

from __future__ import annotations

import argparse
import importlib
import importlib.metadata
import math
import pathlib
import platform

import numpy as np

# Oracle packages are supplied by the separate, owner-approved oracle environment.
mp = importlib.import_module("mpmath")


def ring(points: list, cast: type, *, local: bool) -> tuple:
    """Compute ring sums in edge order using the selected arithmetic."""
    x0, y0 = points[0] if local else (cast(0), cast(0))
    s = sx = sy = perimeter = cast(0)
    for (x, y), (u, v) in zip(points, points[1:] + points[:1], strict=True):
        ax, ay, bx, by = x - x0, y - y0, u - x0, v - y0
        c = ax * by - bx * ay
        s = s + c
        sx = sx + (ax + bx) * c
        sy = sy + (ay + by) * c
        length = mp.sqrt((u - x) ** 2 + (v - y) ** 2) if cast is mp.mpf else np.hypot(u-x, v-y)
        perimeter = perimeter + length
    return abs(s * cast(0.5)), s, sx / (cast(3) * s), sy / (cast(3) * s), perimeter
def evaluate(rings: list, cast: type, *, local: bool) -> list:
    """Subtract hole moments and areas without calling the Rust implementation."""
    points = [[(cast(x), cast(y)) for x, y in r] for r in rings]
    o = points[0][0] if local else (cast(0), cast(0))
    area, cross, dx, dy, perimeter = ring(points[0], cast, local=local)
    mx, my = area * dx, area * dy
    for vertices in points[1:]:
        a, _, dx, dy, p = ring(vertices, cast, local=local)
        first = vertices[0] if local else o
        dx, dy = (first[0] - o[0]) + dx, (first[1] - o[1]) + dy
        area, mx, my, perimeter = area - a, mx - a * dx, my - a * dy, perimeter + p
    return [area, -area if cross < 0 else area, perimeter, o[0] + mx / area, o[1] + my / area]
def rectangle(x: float, y: float, w: float, h: float) -> list:
    """Return a counterclockwise rectangle."""
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
def cases() -> list:
    """Return five valid geometries, including translation and cancellation."""
    square, hole = rectangle(0, 0, 100, 100), rectangle(10, 10, 20, 20)
    ell = [(0, 0), (100, 0), (100, 40), (40, 40), (40, 100), (0, 100)]
    hexagon = [(0, 0), (2048, 0), (3072, 1024), (2048, 2048), (0, 2048), (-1024, 1024)]
    moved = [[(x + 3e9, y + 3e9) for x, y in r]
             for r in (hexagon, rectangle(256, 256, 512, 512))]
    return [("square", [square, hole]),
            ("ell", [ell, rectangle(10, 10, 10, 10), rectangle(10, 60, 10, 20)]),
            ("cw_hole", [square, hole[::-1]]), ("moved_hexagon", moved),
            ("ninety_nine_percent", [square, rectangle(0.5, 0, 99, 100)])]
def write(dtype: type, date: str, target: pathlib.Path) -> None:
    """Write typed inputs, oracle values, measured bounds and coarse X values."""
    eps = float(np.finfo(dtype).eps)
    rows = []
    for label, raw in cases():
        rings = [[(float(dtype(x)), float(dtype(y))) for x, y in r] for r in raw]
        oracle = evaluate(rings, mp.mpf, local=False)
        mirror = evaluate(rings, dtype, local=True)
        xs = evaluate(rings, np.float64, local=False)
        args = ";".join(",".join(repr(v) for point in r for v in point) for r in rings)
        for i, (o, y, x) in enumerate(zip(oracle, mirror, xs, strict=True)):
            scale = float(abs(o)) or 1.0
            error = float(abs(mp.mpf(float(y)) - o)) / (eps * scale)
            k = max(16, 2 ** math.ceil(math.log2(4 * error))) if error else 16
            keep_x = math.isfinite(x) and abs(float(x)-float(o)) <= 1e-6 * scale
            xv = repr(float(x)) if keep_x else "-"
            rows.append([label, args, str(i), "-", repr(float(o)), repr(scale), str(k), xv])
    square = rectangle(0, 0, 100, 100)
    huge = 1e30 if dtype is np.float32 else 1e200
    errors = [([[]], "InvalidInput:outer"),
              ([[(math.nan, 0), (1, 0), (0, 1)]], "InvalidInput:outer"),
              ([square, []], "InvalidInput:holes"),
              ([square, [(0, 0), (1, 0), (2, 0)]], "InvalidInput:holes"),
              ([square, [(math.inf, 0), (1, 0), (0, 1)]], "InvalidInput:holes"),
              ([square, square], "InvalidInput:holes"),
              ([rectangle(0, 0, huge, huge)], "NotFinite")]
    for i, (rings, error) in enumerate(errors):
        args = ";".join(",".join(repr(float(v)) for p in r for v in p) for r in rings)
        rows.append([f"bad{i}", args, "0", error, "nan", "nan", "nan", "-"])
    header = [f"# gen_polygon_holes.py 1.0; date {date}; Python {platform.python_version()}",
              (f"# mpmath {mp.__version__}; numpy {np.__version__}; "
               f"scipy {importlib.metadata.version('scipy')}; precision 60"),
              "# O: mp origin; mirror: local typed; X: float64 origin; drop if error >1e-6*scale.",
              "# Bound: abs(y-o) <= k*eps*scale; k: power of two >=4*mirror error, minimum 16.",
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    body = ["\t".join(["polygon_with_holes_props", "-", *row]) for row in rows]
    target.write_text("\n".join(header + body) + "\n", encoding="utf-8")
def main() -> None:
    """Generate both precisions with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(parents=True, exist_ok=True)
    with mp.workdps(60), np.errstate(all="ignore"):
        write(np.float64, args.date, target / "polygon_holes.tsv")
        write(np.float32, args.date, target / "polygon_holes_f32.tsv")
if __name__ == "__main__":
    main()
