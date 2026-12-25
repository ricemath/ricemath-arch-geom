"""Reference derivatives of the three stair_landings lengths at 50 digits (mpmath).

Written from the formulas in spec/ without reading the Rust derivatives. Writes
tests/data/uncertain_reference_ada3.tsv (same columns as uncertain_reference.tsv:
name, values, std_devs, value, std_dev, gradient). The points are far from a count seam.
"""

from __future__ import annotations

from uncertain_reference import main, mp  # mp precision (50 digits) is set there


def counts(rise, max_riser, max_flight):
    """Riser and flight counts of the plain call, taken at the point (not differentiated)."""
    return (
        max(mp.ceil(mp.mpf(POINT[0]) / POINT[1]), 1),
        max(mp.ceil(mp.mpf(POINT[0]) / POINT[2]), 1),
    )


def riser(rise, max_riser, max_flight, tread, landing):
    return rise / counts(rise, max_riser, max_flight)[0]


def landing_height(rise, max_riser, max_flight, tread, landing):
    n, g = counts(rise, max_riser, max_flight)
    return rise / n * mp.ceil(mp.mpf(n) / g)


def total_run(rise, max_riser, max_flight, tread, landing):
    n, g = counts(rise, max_riser, max_flight)
    return (n - g) * tread + (g - 1) * landing


POINT = (3.0, 0.18, 1.4, 0.28, 1.0, 0.001, 0.0005, 0.001, 0.002, 0.003)
FUNCTIONS = {
    "stair_landings_riser": (5, riser, [POINT]),
    "stair_landings_landing_height": (5, landing_height, [POINT]),
    "stair_landings_total_run": (5, total_run, [POINT]),
}


if __name__ == "__main__":
    main(FUNCTIONS, "uncertain_reference_ada3.tsv")
