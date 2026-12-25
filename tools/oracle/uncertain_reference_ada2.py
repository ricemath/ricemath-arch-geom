"""Reference derivatives of the shade and ramp functions at 50 digits (mpmath).

Written from the formulas in spec/ without reading the Rust derivatives. Writes
tests/data/uncertain_reference_ada2.tsv (same columns as uncertain_reference.tsv:
name, values, std_devs, value, std_dev, gradient). Points are inside the clamps.
"""

from __future__ import annotations

from uncertain_reference import main, mp  # mp precision (50 digits) is set there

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
        [
            (0.5, 0.1, 1.0, 0.8, 0.01, 0.01, 0.02, 0.01),
            (0.5, 0.1, 1.0, -0.8, 0.01, 0.01, 0.02, 0.01),
        ],
    ),
}


if __name__ == "__main__":
    main(FUNCTIONS, "uncertain_reference_ada2.tsv")
