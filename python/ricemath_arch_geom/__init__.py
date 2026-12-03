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
    ShadowAngles,
    StairLayout,
    StairCheck,
    SpiralStairLayout,
    StairLimits,
    FiniteOverhang,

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

shadow_angles = FUNCTIONS['shadow_angles']
shadow_angles_f32 = FUNCTIONS['shadow_angles_f32']
overhang_shade = FUNCTIONS['overhang_shade']
overhang_shade_f32 = FUNCTIONS['overhang_shade_f32']
overhang_projection = FUNCTIONS['overhang_projection']
overhang_projection_f32 = FUNCTIONS['overhang_projection_f32']
fin_shade = FUNCTIONS['fin_shade']
fin_shade_f32 = FUNCTIONS['fin_shade_f32']
finite_overhang_shade = FUNCTIONS['finite_overhang_shade']
finite_overhang_shade_f32 = FUNCTIONS['finite_overhang_shade_f32']
stair_layout = FUNCTIONS['stair_layout']
stair_layout_f32 = FUNCTIONS['stair_layout_f32']
stair_check = FUNCTIONS['stair_check']
stair_check_f32 = FUNCTIONS['stair_check_f32']
spiral_stair_layout = FUNCTIONS['spiral_stair_layout']
spiral_stair_layout_f32 = FUNCTIONS['spiral_stair_layout_f32']
prismoidal_volume = FUNCTIONS['prismoidal_volume']
prismoidal_volume_f32 = FUNCTIONS['prismoidal_volume_f32']
average_end_area_volume = FUNCTIONS['average_end_area_volume']
average_end_area_volume_f32 = FUNCTIONS['average_end_area_volume_f32']
frustum_volume = FUNCTIONS['frustum_volume']
frustum_volume_f32 = FUNCTIONS['frustum_volume_f32']
cone_frustum_volume = FUNCTIONS['cone_frustum_volume']
cone_frustum_volume_f32 = FUNCTIONS['cone_frustum_volume_f32']
spherical_cap_volume = FUNCTIONS['spherical_cap_volume']
spherical_cap_volume_f32 = FUNCTIONS['spherical_cap_volume_f32']
grid_volume = FUNCTIONS['grid_volume']
grid_volume_f32 = FUNCTIONS['grid_volume_f32']
truncated_prism_volume = FUNCTIONS['truncated_prism_volume']
truncated_prism_volume_f32 = FUNCTIONS['truncated_prism_volume_f32']

__all__ = [
    'ShadowAngles',
    'StairLayout',
    'StairCheck',
    'SpiralStairLayout',
    'StairLimits',
    'FiniteOverhang',
    'shadow_angles',
    'shadow_angles_f32',
    'overhang_shade',
    'overhang_shade_f32',
    'overhang_projection',
    'overhang_projection_f32',
    'fin_shade',
    'fin_shade_f32',
    'finite_overhang_shade',
    'finite_overhang_shade_f32',
    'stair_layout',
    'stair_layout_f32',
    'stair_check',
    'stair_check_f32',
    'spiral_stair_layout',
    'spiral_stair_layout_f32',
    'prismoidal_volume',
    'prismoidal_volume_f32',
    'average_end_area_volume',
    'average_end_area_volume_f32',
    'frustum_volume',
    'frustum_volume_f32',
    'cone_frustum_volume',
    'cone_frustum_volume_f32',
    'spherical_cap_volume',
    'spherical_cap_volume_f32',
    'grid_volume',
    'grid_volume_f32',
    'truncated_prism_volume',
    'truncated_prism_volume_f32',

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
