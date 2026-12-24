# Copyright (c) 2026 Kevin J. Rice
"""Print the same geometry and error details as the C example."""

import sys

import pyrmatharchgeom as ag

sys.stdout.write(f"rafter_length: {ag.rafter_length(12, 0.5):.15g}\n")
stair = ag.stair_layout(3, 0.25, 0.5)
sys.stdout.write(
    f"stair_layout: {stair.risers} {stair.treads} {stair.total_run:.15g}\n"
)
polygon = ag.polygon_props([(0, 0), (2, 0), (2, 5.5), (0, 5.5)])
sys.stdout.write(
    f"polygon_props: {polygon.area:.15g} {polygon.perimeter:.15g} "
    f"{polygon.cx:.15g} {polygon.cy:.15g}\n",
)
arc = ag.arc_from_chord_rise(4, 1)
sys.stdout.write(f"arc_from_chord_rise: {arc.radius:.15g} {arc.arc_length:.15g}\n")
sys.stdout.write(f"rafter_length_f32: {ag.rafter_length_f32(12, 0.5):.6g}\n")
try:
    ag.rafter_length(12, -1)
except ag.InvalidInputError as error:
    sys.stdout.write(
        f"error: {error.status} {error.kind} {error.kind_name} "
        f"{error.position} {error.name} {error.reason}\n",
    )
