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
    HipValley,
    PolygonProps,
    RampCheck,
    RampLayout,
)
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_archgeom_version().decode()
pitch_angle = FUNCTIONS["pitch_angle"]
pitch_angle_f32 = FUNCTIONS["pitch_angle_f32"]
pitch_from_angle = FUNCTIONS["pitch_from_angle"]
pitch_from_angle_f32 = FUNCTIONS["pitch_from_angle_f32"]
slope_factor = FUNCTIONS["slope_factor"]
slope_factor_f32 = FUNCTIONS["slope_factor_f32"]
rafter_length = FUNCTIONS["rafter_length"]
rafter_length_f32 = FUNCTIONS["rafter_length_f32"]
arc_from_chord_rise = FUNCTIONS["arc_from_chord_rise"]
arc_from_chord_rise_f32 = FUNCTIONS["arc_from_chord_rise_f32"]
arc_from_radius_angle = FUNCTIONS["arc_from_radius_angle"]
arc_from_radius_angle_f32 = FUNCTIONS["arc_from_radius_angle_f32"]
polygon_props = FUNCTIONS["polygon_props"]
polygon_props_f32 = FUNCTIONS["polygon_props_f32"]
polygon_volume_under_plane = FUNCTIONS["polygon_volume_under_plane"]
polygon_volume_under_plane_f32 = FUNCTIONS["polygon_volume_under_plane_f32"]
polygon_with_holes_props = FUNCTIONS["polygon_with_holes_props"]
polygon_with_holes_props_f32 = FUNCTIONS["polygon_with_holes_props_f32"]
curved_ramp_slopes = FUNCTIONS["curved_ramp_slopes"]
curved_ramp_slopes_f32 = FUNCTIONS["curved_ramp_slopes_f32"]
resultant_slope = FUNCTIONS["resultant_slope"]
resultant_slope_f32 = FUNCTIONS["resultant_slope_f32"]
ramp_layout = FUNCTIONS["ramp_layout"]
ramp_layout_f32 = FUNCTIONS["ramp_layout_f32"]
ramp_check = FUNCTIONS["ramp_check"]
ramp_check_f32 = FUNCTIONS["ramp_check_f32"]
hip_valley = FUNCTIONS["hip_valley"]
hip_valley_f32 = FUNCTIONS["hip_valley_f32"]
hip_valley_at_corner = FUNCTIONS["hip_valley_at_corner"]
hip_valley_at_corner_f32 = FUNCTIONS["hip_valley_at_corner_f32"]
roof_surface_area = FUNCTIONS["roof_surface_area"]
roof_surface_area_f32 = FUNCTIONS["roof_surface_area_f32"]
gable_end_area = FUNCTIONS["gable_end_area"]
gable_end_area_f32 = FUNCTIONS["gable_end_area_f32"]

__all__ = [
    "ArcSegment",
    "ArchGeomError",
    "CurvedRampSlopes",
    "HipValley",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NotFiniteError",
    "NullPointerError",
    "PanicError",
    "PolygonProps",
    "RampCheck",
    "RampLayout",
    "UnknownError",
    "arc_from_chord_rise",
    "arc_from_chord_rise_f32",
    "arc_from_radius_angle",
    "arc_from_radius_angle_f32",
    "curved_ramp_slopes",
    "curved_ramp_slopes_f32",
    "gable_end_area",
    "gable_end_area_f32",
    "hip_valley",
    "hip_valley_at_corner",
    "hip_valley_at_corner_f32",
    "hip_valley_f32",
    "pitch_angle",
    "pitch_angle_f32",
    "pitch_from_angle",
    "pitch_from_angle_f32",
    "polygon_props",
    "polygon_props_f32",
    "polygon_volume_under_plane",
    "polygon_volume_under_plane_f32",
    "polygon_with_holes_props",
    "polygon_with_holes_props_f32",
    "rafter_length",
    "rafter_length_f32",
    "ramp_check",
    "ramp_check_f32",
    "ramp_layout",
    "ramp_layout_f32",
    "resultant_slope",
    "resultant_slope_f32",
    "roof_surface_area",
    "roof_surface_area_f32",
    "slope_factor",
    "slope_factor_f32",
]
