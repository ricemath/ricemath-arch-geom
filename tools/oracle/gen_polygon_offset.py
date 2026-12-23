"""Generate exact rational polygon offset reference rows without calling the Rust crate."""

from __future__ import annotations

import argparse
import importlib.metadata
import math
import pathlib
import platform
from fractions import Fraction as Q
from itertools import chain

import numpy as np


def length(dx: Q, dy: Q) -> Q:
    """Exact Euclidean length; the inputs are chosen so that it is rational."""
    scale = math.lcm(dx.denominator, dy.denominator)
    a, b = int(dx * scale), int(dy * scale)
    root = math.isqrt(a * a + b * b)
    assert root * root == a * a + b * b, "edge length is not rational"
    return Q(root, scale)


def orientation(ring: list) -> int:
    """Sign of the shoelace sum: 1 counterclockwise, -1 clockwise."""
    total = sum(
        (
            p[0] * q[1] - p[1] * q[0]
            for p, q in zip(ring, ring[1:] + ring[:1], strict=True)
        ),
        Q(0),
    )
    return 1 if total > 0 else -1


def exact_offset(ring: list, dist: Q, limit: Q) -> list:
    """Mitre tips with a bevel where lines diverge and the mitre ratio exceeds the limit."""
    sign = orientation(ring)
    count = len(ring)
    result = []
    for i, p in enumerate(ring):
        a, b = ring[i - 1], ring[(i + 1) % count]
        e1, e2 = (p[0] - a[0], p[1] - a[1]), (b[0] - p[0], b[1] - p[1])
        l1, l2 = length(*e1), length(*e2)
        n1 = (sign * e1[1] / l1, -sign * e1[0] / l1)
        n2 = (sign * e2[1] / l2, -sign * e2[0] / l2)
        cos = n1[0] * n2[0] + n1[1] * n2[1]
        turn = sign * (e1[0] * e2[1] - e1[1] * e2[0])
        if dist * turn > 0 and limit * limit * (1 + cos) < 2:
            result.append((p[0] + dist * n1[0], p[1] + dist * n1[1]))
            result.append((p[0] + dist * n2[0], p[1] + dist * n2[1]))
        else:
            k = dist / (1 + cos)
            result.append((p[0] + k * (n1[0] + n2[0]), p[1] + k * (n1[1] + n2[1])))
    return result


def line_offset(ring: list, dist: float, limit: float) -> list:
    """Route X: intersect the shifted edge lines with numpy and decide bevels by angle."""
    pts = np.array(ring, dtype=np.float64)
    sign = float(orientation([tuple(map(Q, p)) for p in ring]))
    count = len(pts)
    result = []
    for i in range(count):
        a, p, b = pts[i - 1], pts[i], pts[(i + 1) % count]
        d1, d2 = (p - a) / np.hypot(*(p - a)), (b - p) / np.hypot(*(b - p))
        m1 = sign * np.array([d1[1], -d1[0]])
        m2 = sign * np.array([d2[1], -d2[0]])
        turn = sign * (d1[0] * d2[1] - d1[1] * d2[0])
        half = np.arccos(np.clip(np.dot(d1, d2), -1.0, 1.0)) / 2.0
        ratio = 1.0 / np.cos(half)
        if dist * turn > 0 and ratio > limit:
            result.append(p + dist * m1)
            result.append(p + dist * m2)
        else:
            matrix = np.array([d1, -d2]).T
            t = np.linalg.solve(matrix, (p + dist * m2) - (p + dist * m1))
            result.append(p + dist * m1 + t[0] * d1)
    return result


def main() -> None:
    """Write tests/data/polygon_tools/polygon_offset.tsv with a caller-supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = (
        pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "polygon_tools"
    )
    root.mkdir(parents=True, exist_ok=True)
    square = [(0, 0), (4, 0), (4, 4), (0, 4)]
    ell = [(0, 0), (4, 0), (4, 1), (1, 1), (1, 4), (0, 4)]
    tri = [(0, 0), (4, 0), (0, 3)]
    cases = [
        ("square_out", square, Q(1), Q(2)),
        ("square_in", square, Q(-1), Q(2)),
        ("ell_out", ell, Q(1, 2), Q(2)),
        ("ell_in", ell, Q(-1, 4), Q(2)),
        ("ell_in_cut", ell, Q(-1, 4), Q(1)),
        ("ell_clockwise", ell[::-1], Q(1, 2), Q(2)),
        ("triangle_cut", tri, Q(1), Q(3)),
        ("triangle_mitre", tri, Q(1), Q(4)),
        ("triangle_in", tri, Q(-1, 2), Q(3)),
        ("translated", [(x + 1024, y - 2048) for x, y in ell], Q(1, 2), Q(2)),
    ]
    header = [
        (
            f"# generator: gen_polygon_offset.py 1.0; date {args.date}; "
            f"Python {platform.python_version()}"
        ),
        (
            f"# exact Fraction arithmetic; numpy {np.__version__}; "
            f"mpmath {importlib.metadata.version('mpmath')}; "
            f"scipy {importlib.metadata.version('scipy')}; precision exact"
        ),
        "# Bound abs(y-o)<=32*eps*max(1,abs(o)); all cases use small rational inputs.",
        "# X intersects numpy shifted lines and decides bevels by angle; no Rust call.",
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx",
    ]
    rows = []
    for label, ring, dist, limit in cases:
        exact = exact_offset([tuple(map(Q, p)) for p in ring], dist, limit)
        coarse = line_offset(ring, float(dist), float(limit))
        values = [Q(len(exact)), *chain.from_iterable(exact)]
        xs = [len(coarse), *chain.from_iterable(map(tuple, coarse))]
        text = ";".join(
            [
                ",".join(map(str, chain.from_iterable(ring))),
                f"{float(dist)!r},{float(limit)!r}",
            ]
        )
        for i, (value, x) in enumerate(zip(values, xs, strict=True)):
            rows.append(
                "\t".join(
                    [
                        "polygon_offset",
                        "-",
                        label,
                        text,
                        str(i),
                        "-",
                        repr(float(value)),
                        repr(max(1.0, abs(float(value)))),
                        "32",
                        repr(float(x)),
                    ]
                )
            )
    (root / "polygon_offset.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
