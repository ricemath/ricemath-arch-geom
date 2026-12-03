# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings for the C library of ricemath-arch-geom."""

from __future__ import annotations

from ._errors import (
    ArchGeomError,
    InvalidInputError,
    NotFiniteError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import (
    FUNCTIONS,
    ArcSegment,
    CurvedRampSlopes,
    FiniteOverhang,
    HipValley,
    PolygonProps,
    RampCheck,
    RampLayout,
    ShadowAngles,
    SpiralStairLayout,
    StairCheck,
    StairLayout,
    StairLimits,
)
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_archgeom_version().decode()
globals().update(FUNCTIONS)

__all__ = ["ArcSegment", "ArchGeomError", "CurvedRampSlopes", "FiniteOverhang", "HipValley"]
__all__ += ["InvalidInputError", "LibraryNotFoundError", "NotFiniteError", "NullPointerError"]
__all__ += ["PanicError", "PolygonProps", "RampCheck", "RampLayout", "ShadowAngles"]
__all__ += ["SpiralStairLayout", "StairCheck", "StairLayout", "StairLimits", "UnknownError"]
__all__ += ["arc_from_chord_rise", "arc_from_chord_rise_f32", "arc_from_radius_angle"]
__all__ += ["arc_from_radius_angle_f32", "average_end_area_volume", "average_end_area_volume_f32"]
__all__ += ["cone_frustum_volume", "cone_frustum_volume_f32", "curved_ramp_slopes"]
__all__ += ["curved_ramp_slopes_f32", "fin_shade", "fin_shade_f32", "finite_overhang_shade"]
__all__ += ["finite_overhang_shade_f32", "frustum_volume", "frustum_volume_f32", "gable_end_area"]
__all__ += ["gable_end_area_f32", "grid_volume", "grid_volume_f32", "hip_valley"]
__all__ += ["hip_valley_at_corner", "hip_valley_at_corner_f32", "hip_valley_f32"]
__all__ += ["overhang_projection", "overhang_projection_f32", "overhang_shade"]
__all__ += ["overhang_shade_f32", "pitch_angle", "pitch_angle_f32", "pitch_from_angle"]
__all__ += ["pitch_from_angle_f32", "polygon_props", "polygon_props_f32"]
__all__ += ["polygon_volume_under_plane", "polygon_volume_under_plane_f32"]
__all__ += ["polygon_with_holes_props", "polygon_with_holes_props_f32", "prismoidal_volume"]
__all__ += ["prismoidal_volume_f32", "rafter_length", "rafter_length_f32", "ramp_check"]
__all__ += ["ramp_check_f32", "ramp_layout", "ramp_layout_f32", "resultant_slope"]
__all__ += ["resultant_slope_f32", "roof_surface_area", "roof_surface_area_f32", "shadow_angles"]
__all__ += ["shadow_angles_f32", "slope_factor", "slope_factor_f32", "spherical_cap_volume"]
__all__ += ["spherical_cap_volume_f32", "spiral_stair_layout", "spiral_stair_layout_f32"]
__all__ += ["stair_check", "stair_check_f32", "stair_layout", "stair_layout_f32"]
__all__ += ["truncated_prism_volume", "truncated_prism_volume_f32"]


def __getattr__(name: str) -> object:
    """Resolve factory-generated functions for module introspection."""
    try:
        return FUNCTIONS[name]
    except KeyError as error:
        raise AttributeError(name) from error
