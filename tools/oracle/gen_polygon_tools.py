"""Generate exact rational polygon reference rows without calling the Rust crate."""

from __future__ import annotations

import argparse
import importlib.metadata
import pathlib
import platform
from fractions import Fraction as Q
from itertools import chain

import numpy as np


def determinant(a: tuple, b: tuple, p: tuple) -> Q:
    """Oriented twice-area in rational arithmetic."""
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])


def cut(vertices: list, a: tuple, b: tuple) -> list:
    """Intersect rational segments with a rational closed half-plane."""
    result = []
    for p, q in zip(vertices, vertices[1:] + vertices[:1], strict=True):
        u, v = determinant(a, b, p), determinant(a, b, q)
        if u >= 0:
            result.append(p)
        if u * v < 0:
            result.append(
                tuple((v * x - u * y) / (v - u) for x, y in zip(p, q, strict=True))
            )
    return result if len(result) >= 3 else []


def float_cut(vertices: list, a: tuple, b: tuple) -> list:
    """Independent float64 line-equation evaluation for route X."""
    result = []
    start, end = np.array(a, dtype=np.float64), np.array(b, dtype=np.float64)
    normal = np.array([start[1] - end[1], end[0] - start[0]])
    for first, second in zip(vertices, vertices[1:] + vertices[:1], strict=True):
        p, q = np.array(first, dtype=np.float64), np.array(second, dtype=np.float64)
        d, e = np.dot(normal, p - start), np.dot(normal, q - start)
        if d >= 0:
            result.append(p)
        if d * e < 0:
            result.append((e * p - d * q) / (e - d))
    return result if len(result) >= 3 else []


def area(vertices: list) -> Q:
    """Exact shoelace area, independent of the triangulation algorithm."""
    return (
        abs(
            sum(
                (
                    p[0] * q[1] - p[1] * q[0]
                    for p, q in zip(vertices, vertices[1:] + vertices[:1], strict=True)
                ),
                Q(0),
            )
        )
        / 2
    )


def write(name: str, cases: list, date: str, target: pathlib.Path) -> None:
    """Write exact O coordinates or area and numpy float64 X checks; k=16 minimum."""
    header = [
        f"# generator: gen_polygon_tools.py 1.0; date {date}; Python {platform.python_version()}",
        (
            f"# exact Fraction arithmetic; numpy {np.__version__}; "
            f"mpmath {importlib.metadata.version('mpmath')}; "
            f"scipy {importlib.metadata.version('scipy')}; precision exact"
        ),
        "# Bound abs(y-o)<=16*eps*max(1,abs(o)); all cases use small integer inputs.",
        "# X uses independent numpy line equations and shoelace areas; no Rust call.",
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx",
    ]
    rows = []
    for label, raw, raw_clip in cases:
        ring = [tuple(map(Q, p)) for p in raw]
        clip = [tuple(map(Q, p)) for p in raw_clip]
        if name == "polygon_triangulate":
            values = [Q(len(ring) - 2), area(ring)]
            points = np.array(raw, dtype=np.float64)
            following = np.roll(points, -1, axis=0)
            xs = [
                len(ring) - 2,
                abs(
                    np.sum(
                        points[:, 0] * following[:, 1] - points[:, 1] * following[:, 0]
                    )
                )
                / 2,
            ]
        else:
            result = ring
            coarse_result = raw
            edges = (
                [(clip[0], clip[1])]
                if name.endswith("half_plane")
                else list(zip(clip, clip[1:] + clip[:1], strict=True))
            )
            for a, b in edges:
                result = cut(result, a, b)
                coarse_result = float_cut(coarse_result, a, b)
            values = [Q(len(result)), *chain.from_iterable(result)]
            xs = np.array(
                [len(coarse_result), *chain.from_iterable(coarse_result)],
                dtype=np.float64,
            )
        args = ";".join(
            ",".join(map(str, chain.from_iterable(r))) for r in (raw, raw_clip)
        )
        for i, (value, coarse) in enumerate(zip(values, xs, strict=True)):
            rows.append(
                "\t".join(
                    [
                        name,
                        "-",
                        label,
                        args,
                        str(i),
                        "-",
                        repr(float(value)),
                        repr(max(1.0, abs(float(value)))),
                        "16",
                        repr(float(coarse)),
                    ]
                )
            )
    target.write_text("\n".join(header + rows) + "\n", encoding="utf-8")


def main() -> None:
    """Produce references with a caller-supplied reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = (
        pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "polygon_tools"
    )
    root.mkdir(parents=True, exist_ok=True)
    square = [(0, 0), (4, 0), (4, 4), (0, 4)]
    ell = [(0, 0), (4, 0), (4, 1), (1, 1), (1, 4), (0, 4)]
    triangle = [(0, 0), (5, 0), (0, 3)]
    tri = [
        ("square", square, []),
        ("concave", ell, []),
        ("triangle", triangle, []),
        ("clockwise", ell[::-1], []),
        ("translated", [(x + 1024, y - 2048) for x, y in ell], []),
    ]
    half = [
        ("vertical", square, [(2, -1), (2, 5)]),
        ("rational", triangle, [(1, -1), (1, 4)]),
        ("diagonal", square, [(0, 3), (3, 0)]),
        ("concave", ell, [(3, 5), (3, -1)]),
        ("outside", square, [(-1, -1), (-1, 5)]),
        ("touch", square, [(0, 0), (0, 1)]),
    ]
    convex = [
        ("inner", square, [(1, 1), (3, 1), (3, 3), (1, 3)]),
        ("rational", triangle, [(1, -1), (4, -1), (4, 4), (1, 4)]),
        ("concave", ell, [(-1, -1), (5, -1), (5, 5), (-1, 5)]),
    ]
    for name, cases in (
        ("polygon_triangulate", tri),
        ("polygon_clip_half_plane", half),
        ("polygon_clip_convex", convex),
    ):
        write(name, cases, args.date, root / f"{name}.tsv")


if __name__ == "__main__":
    main()
