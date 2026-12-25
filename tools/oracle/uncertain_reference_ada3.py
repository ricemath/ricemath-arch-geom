"""Reference derivatives of the three stair_landings lengths at 50 digits (mpmath).

Written from the formulas in spec/ without reading the Rust derivatives. Writes
tests/data/uncertain_reference_ada3.tsv (same columns as uncertain_reference.tsv:
name, values, std_devs, value, std_dev, gradient). The points are far from a count seam.
"""

from __future__ import annotations

from typing import Any

from uncertain_reference import main, mp  # mp precision (50 digits) is set there

POINT_COUNTS = (3.0, 0.18, 1.4)


def counts() -> tuple[Any, Any]:
    """Riser and flight counts of the plain call, taken at the point (not differentiated)."""
    return (
        max(mp.ceil(mp.mpf(POINT_COUNTS[0]) / POINT_COUNTS[1]), 1),
        max(mp.ceil(mp.mpf(POINT_COUNTS[0]) / POINT_COUNTS[2]), 1),
    )


POINT = (3.0, 0.18, 1.4, 0.28, 1.0, 0.001, 0.0005, 0.001, 0.002, 0.003)
FUNCTIONS = {
    "stair_landings_riser": (5, lambda rise, _mr, _mf, _t, _l: rise / counts()[0], [POINT]),
    "stair_landings_landing_height": (
        5,
        lambda rise, _mr, _mf, _t, _l: (
            rise / counts()[0] * mp.ceil(mp.mpf(counts()[0]) / counts()[1])
        ),
        [POINT],
    ),
    "stair_landings_total_run": (
        5,
        lambda _r, _mr, _mf, tread, landing: (
            (counts()[0] - counts()[1]) * tread + (counts()[1] - 1) * landing
        ),
        [POINT],
    ),
}


if __name__ == "__main__":
    main(FUNCTIONS, "uncertain_reference_ada3.tsv")
