# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Sequence
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from types import ModuleType
from typing import Any, ClassVar, Protocol, TypeAlias, overload

__all__ = [
    "ArcSegment",
    "ArchGeomError",
    "CurvedRampSlopes",
    "HipValley",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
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

class _Float32(Protocol):
    def __float__(self) -> float: ...
    @property
    def itemsize(self) -> int: ...

_Number: TypeAlias = float | int | Fraction | _Float32

__version__: str

class ArchGeomError(Exception):
    kind_value: ClassVar[int]
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class LibraryNotFoundError(OSError): ...
class InvalidInputError(ArchGeomError, ValueError): ...
class NotFiniteError(ArchGeomError, ArithmeticError): ...
class NullPointerError(ArchGeomError): ...
class PanicError(ArchGeomError): ...
class UnknownError(ArchGeomError): ...

@dataclass(frozen=True)
class ArcSegment:
    radius: float
    angle: float
    chord: float
    rise: float
    arc_length: float
    area: float

@dataclass(frozen=True)
class CurvedRampSlopes:
    inner: float
    centre: float
    outer: float
    centre_length: float

@dataclass(frozen=True)
class HipValley:
    plan_length: float
    length: float
    pitch: float
    plan_angle: float
    dihedral: float

@dataclass(frozen=True)
class PolygonProps:
    area: float
    signed_area: float
    perimeter: float
    cx: float
    cy: float

@dataclass(frozen=True)
class RampCheck:
    slope_ok: bool
    rise_ok: bool
    all_ok: bool

@dataclass(frozen=True)
class RampLayout:
    runs: int
    run_rise: float
    run_length: float
    slope_length: float
    total_length: float
    angle: float

NATIVE_PYO3: ModuleType | None

@overload
def pitch_angle(rise: _Number, run: _Number) -> float: ...
@overload
def pitch_angle(rise: _M, run: _M) -> _Result: ...
@overload
def pitch_angle_f32(rise: float, run: float) -> float: ...
@overload
def pitch_angle_f32(rise: _M, run: _M) -> _Result: ...
@overload
def pitch_from_angle(angle: _Number) -> float: ...
@overload
def pitch_from_angle(angle: _M) -> _Result: ...
@overload
def pitch_from_angle_f32(angle: float) -> float: ...
@overload
def pitch_from_angle_f32(angle: _M) -> _Result: ...
@overload
def slope_factor(pitch: _Number) -> float: ...
@overload
def slope_factor(pitch: _M) -> _Result: ...
@overload
def slope_factor_f32(pitch: float) -> float: ...
@overload
def slope_factor_f32(pitch: _M) -> _Result: ...
@overload
def rafter_length(run: _Number, pitch: _Number) -> float: ...
@overload
def rafter_length(run: _M, pitch: _M) -> _Result: ...
@overload
def rafter_length_f32(run: float, pitch: float) -> float: ...
@overload
def rafter_length_f32(run: _M, pitch: _M) -> _Result: ...
@overload
def arc_from_chord_rise(chord: _Number, rise: _Number) -> ArcSegment: ...
@overload
def arc_from_chord_rise(chord: _M, rise: _M) -> _Result: ...
@overload
def arc_from_chord_rise_f32(chord: float, rise: float) -> ArcSegment: ...
@overload
def arc_from_chord_rise_f32(chord: _M, rise: _M) -> _Result: ...
@overload
def arc_from_radius_angle(radius: _Number, angle: _Number) -> ArcSegment: ...
@overload
def arc_from_radius_angle(radius: _M, angle: _M) -> _Result: ...
@overload
def arc_from_radius_angle_f32(radius: float, angle: float) -> ArcSegment: ...
@overload
def arc_from_radius_angle_f32(radius: _M, angle: _M) -> _Result: ...
def polygon_props(vertices: Sequence[Sequence[float]]) -> PolygonProps: ...
def polygon_props_f32(vertices: Sequence[Sequence[float]]) -> PolygonProps: ...
def polygon_volume_under_plane(
    vertices: Sequence[Sequence[float]],
    z0: _Number,
    gx: _Number,
    gy: _Number,
) -> float: ...
def polygon_volume_under_plane_f32(
    vertices: Sequence[Sequence[float]],
    z0: float,
    gx: float,
    gy: float,
) -> float: ...
def polygon_with_holes_props(
    outer: Sequence[Sequence[float]],
    holes: Sequence[Sequence[Sequence[float]]],
) -> PolygonProps: ...
def polygon_with_holes_props_f32(
    outer: Sequence[Sequence[float]],
    holes: Sequence[Sequence[Sequence[float]]],
) -> PolygonProps: ...
@overload
def curved_ramp_slopes(
    rise: _Number,
    turn: _Number,
    centre_radius: _Number,
    width: _Number,
) -> CurvedRampSlopes: ...
@overload
def curved_ramp_slopes(
    rise: _M,
    turn: _M,
    centre_radius: _M,
    width: _M,
) -> _Result: ...
@overload
def curved_ramp_slopes_f32(
    rise: float,
    turn: float,
    centre_radius: float,
    width: float,
) -> CurvedRampSlopes: ...
@overload
def curved_ramp_slopes_f32(
    rise: _M,
    turn: _M,
    centre_radius: _M,
    width: _M,
) -> _Result: ...
@overload
def resultant_slope(running: _Number, cross: _Number) -> float: ...
@overload
def resultant_slope(running: _M, cross: _M) -> _Result: ...
@overload
def resultant_slope_f32(running: float, cross: float) -> float: ...
@overload
def resultant_slope_f32(running: _M, cross: _M) -> _Result: ...
@overload
def ramp_layout(
    total_rise: _Number,
    max_slope: _Number,
    max_run_rise: _Number,
    landing: _Number,
) -> RampLayout: ...
@overload
def ramp_layout(
    total_rise: _M,
    max_slope: _M,
    max_run_rise: _M,
    landing: _M,
) -> _Result: ...
@overload
def ramp_layout_f32(
    total_rise: float,
    max_slope: float,
    max_run_rise: float,
    landing: float,
) -> RampLayout: ...
@overload
def ramp_layout_f32(
    total_rise: _M,
    max_slope: _M,
    max_run_rise: _M,
    landing: _M,
) -> _Result: ...
def ramp_check(
    rise: _Number, run: _Number, max_slope: _Number, max_run_rise: _Number
) -> RampCheck: ...
def ramp_check_f32(rise: float, run: float, max_slope: float, max_run_rise: float) -> RampCheck: ...
@overload
def hip_valley(rise: _Number, pitch_a: _Number, pitch_b: _Number) -> HipValley: ...
@overload
def hip_valley(rise: _M, pitch_a: _M, pitch_b: _M) -> _Result: ...
@overload
def hip_valley_f32(rise: float, pitch_a: float, pitch_b: float) -> HipValley: ...
@overload
def hip_valley_f32(rise: _M, pitch_a: _M, pitch_b: _M) -> _Result: ...
@overload
def hip_valley_at_corner(
    rise: _Number,
    pitch_a: _Number,
    pitch_b: _Number,
    corner: _Number,
) -> HipValley: ...
@overload
def hip_valley_at_corner(
    rise: _M,
    pitch_a: _M,
    pitch_b: _M,
    corner: _M,
) -> _Result: ...
@overload
def hip_valley_at_corner_f32(
    rise: float,
    pitch_a: float,
    pitch_b: float,
    corner: float,
) -> HipValley: ...
@overload
def hip_valley_at_corner_f32(
    rise: _M,
    pitch_a: _M,
    pitch_b: _M,
    corner: _M,
) -> _Result: ...
@overload
def roof_surface_area(plan_area: _Number, pitch: _Number) -> float: ...
@overload
def roof_surface_area(plan_area: _M, pitch: _M) -> _Result: ...
@overload
def roof_surface_area_f32(plan_area: float, pitch: float) -> float: ...
@overload
def roof_surface_area_f32(plan_area: _M, pitch: _M) -> _Result: ...
@overload
def gable_end_area(span: _Number, pitch: _Number) -> float | Fraction: ...
@overload
def gable_end_area(span: _M, pitch: _M) -> _Result: ...
@overload
def gable_end_area_f32(span: float, pitch: float) -> float: ...
@overload
def gable_end_area_f32(span: _M, pitch: _M) -> _Result: ...

_F: TypeAlias = float  # Both native precisions return Python floats.

class Measured(Protocol):
    nominal: float
    std_dev: float

_M: TypeAlias = float | Measured
_Result: TypeAlias = Any

class NearLimitWarning(UserWarning): ...

_Points: TypeAlias = Sequence[Sequence[_F]]
_Heights: TypeAlias = Sequence[_F]

@dataclass(frozen=True)
class ShadowAngles:
    horizontal: _F
    vertical: _F
    facing: bool

@dataclass(frozen=True)
class StairLayout:
    risers: int
    riser: _F
    treads: int
    total_run: _F
    angle: _F
    nosing_line: _F
    step_sum: _F

@dataclass(frozen=True)
class StairDesign:
    risers: int
    riser: _F
    treads: int
    total_run: _F
    angle: _F
    nosing_line: _F
    step_sum: _F
    riser_ok: bool
    tread_ok: bool
    step_sum_ok: bool
    all_ok: bool
    opening_start: _F | None

@dataclass(frozen=True)
class RoofAreas:
    plan_area: _F
    roof_area: _F
    eave_length: _F
    ridge_length: _F
    rake_length: _F
    hip_length: _F
    gable_wall_area: _F
    rise: _F
    rafter_length: _F

class RoofKind(IntEnum):
    GABLE = 0
    HIP = 1

@dataclass(frozen=True)
class StairCheck:
    riser_ok: bool
    tread_ok: bool
    step_sum_ok: bool
    all_ok: bool

@dataclass(frozen=True)
class SpiralStairLayout:
    risers: int
    riser: _F
    treads: int
    tread_angle: _F
    walkline_tread: _F
    walkline_angle: _F
    rise_per_turn: _F

@dataclass(frozen=True)
class StairLimits:
    riser_min: _F
    riser_max: _F
    tread_min: _F
    tread_max: _F
    step_sum_min: _F
    step_sum_max: _F

@dataclass(frozen=True)
class FiniteOverhang:
    projection: _F
    gap: _F
    left: _F
    right: _F

@overload
def shadow_angles(altitude: _F, azimuth: _F, wall_azimuth: _F) -> ShadowAngles: ...
@overload
def shadow_angles(altitude: _M, azimuth: _M, wall_azimuth: _M) -> _Result: ...
@overload
def shadow_angles_f32(altitude: _F, azimuth: _F, wall_azimuth: _F) -> ShadowAngles: ...
@overload
def shadow_angles_f32(altitude: _M, azimuth: _M, wall_azimuth: _M) -> _Result: ...
@overload
def overhang_shade(projection: _F, gap: _F, height: _F, vertical_angle: _F) -> _F: ...
@overload
def overhang_shade(projection: _M, gap: _M, height: _M, vertical_angle: _M) -> _Result: ...
@overload
def overhang_shade_f32(projection: _F, gap: _F, height: _F, vertical_angle: _F) -> _F: ...
@overload
def overhang_shade_f32(projection: _M, gap: _M, height: _M, vertical_angle: _M) -> _Result: ...
@overload
def overhang_projection(gap: _F, height: _F, vertical_angle: _F, fraction: _F) -> _F: ...
@overload
def overhang_projection(gap: _M, height: _M, vertical_angle: _M, fraction: _M) -> _Result: ...
@overload
def overhang_projection_f32(gap: _F, height: _F, vertical_angle: _F, fraction: _F) -> _F: ...
@overload
def overhang_projection_f32(gap: _M, height: _M, vertical_angle: _M, fraction: _M) -> _Result: ...
@overload
def fin_shade(projection: _F, gap: _F, width: _F, horizontal_angle: _F) -> _F: ...
@overload
def fin_shade(projection: _M, gap: _M, width: _M, horizontal_angle: _M) -> _Result: ...
@overload
def fin_shade_f32(projection: _F, gap: _F, width: _F, horizontal_angle: _F) -> _F: ...
@overload
def fin_shade_f32(projection: _M, gap: _M, width: _M, horizontal_angle: _M) -> _Result: ...
@overload
def finite_overhang_shade(
    overhang: FiniteOverhang,
    width: _F,
    height: _F,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> _F: ...
@overload
def finite_overhang_shade(
    overhang: object,
    width: _M,
    height: _M,
    vertical_angle: _M,
    horizontal_angle: _M,
) -> _Result: ...
@overload
def finite_overhang_shade_f32(
    overhang: FiniteOverhang,
    width: _F,
    height: _F,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> _F: ...
@overload
def finite_overhang_shade_f32(
    overhang: object,
    width: _M,
    height: _M,
    vertical_angle: _M,
    horizontal_angle: _M,
) -> _Result: ...
@overload
def stair_layout(total_rise: _F, max_riser: _F, tread: _F) -> StairLayout: ...
@overload
def stair_layout(total_rise: _M, max_riser: _M, tread: _M) -> _Result: ...
@overload
def stair_layout_f32(total_rise: _F, max_riser: _F, tread: _F) -> StairLayout: ...
@overload
def stair_layout_f32(total_rise: _M, max_riser: _M, tread: _M) -> _Result: ...
def stair_design(
    total_rise: _F,
    max_riser: _F,
    tread: _F,
    limits: StairLimits,
    opening_height: _F,
    min_clear: _F,
) -> StairDesign: ...
def stair_design_f32(
    total_rise: _F,
    max_riser: _F,
    tread: _F,
    limits: StairLimits,
    opening_height: _F,
    min_clear: _F,
) -> StairDesign: ...
def roof_areas(kind: RoofKind, length: _F, width: _F, pitch: _F, overhang: _F) -> RoofAreas: ...
def roof_areas_f32(kind: RoofKind, length: _F, width: _F, pitch: _F, overhang: _F) -> RoofAreas: ...
def stair_check(riser: _F, tread: _F, limits: StairLimits) -> StairCheck: ...
def stair_check_f32(riser: _F, tread: _F, limits: StairLimits) -> StairCheck: ...
@overload
def spiral_stair_layout(
    total_rise: _F,
    max_riser: _F,
    turn: _F,
    walkline_radius: _F,
) -> SpiralStairLayout: ...
@overload
def spiral_stair_layout(
    total_rise: _M,
    max_riser: _M,
    turn: _M,
    walkline_radius: _M,
) -> _Result: ...
@overload
def spiral_stair_layout_f32(
    total_rise: _F,
    max_riser: _F,
    turn: _F,
    walkline_radius: _F,
) -> SpiralStairLayout: ...
@overload
def spiral_stair_layout_f32(
    total_rise: _M,
    max_riser: _M,
    turn: _M,
    walkline_radius: _M,
) -> _Result: ...
@overload
def prismoidal_volume(a1: _F, am: _F, a2: _F, length: _F) -> _F: ...
@overload
def prismoidal_volume(a1: _M, am: _M, a2: _M, length: _M) -> _Result: ...
@overload
def prismoidal_volume_f32(a1: _F, am: _F, a2: _F, length: _F) -> _F: ...
@overload
def prismoidal_volume_f32(a1: _M, am: _M, a2: _M, length: _M) -> _Result: ...
@overload
def average_end_area_volume(a1: _F, a2: _F, length: _F) -> _F: ...
@overload
def average_end_area_volume(a1: _M, a2: _M, length: _M) -> _Result: ...
@overload
def average_end_area_volume_f32(a1: _F, a2: _F, length: _F) -> _F: ...
@overload
def average_end_area_volume_f32(a1: _M, a2: _M, length: _M) -> _Result: ...
@overload
def frustum_volume(a1: _F, a2: _F, height: _F) -> _F: ...
@overload
def frustum_volume(a1: _M, a2: _M, height: _M) -> _Result: ...
@overload
def frustum_volume_f32(a1: _F, a2: _F, height: _F) -> _F: ...
@overload
def frustum_volume_f32(a1: _M, a2: _M, height: _M) -> _Result: ...
@overload
def cone_frustum_volume(r1: _F, r2: _F, height: _F) -> _F: ...
@overload
def cone_frustum_volume(r1: _M, r2: _M, height: _M) -> _Result: ...
@overload
def cone_frustum_volume_f32(r1: _F, r2: _F, height: _F) -> _F: ...
@overload
def cone_frustum_volume_f32(r1: _M, r2: _M, height: _M) -> _Result: ...
@overload
def spherical_cap_volume(radius: _F, height: _F) -> _F: ...
@overload
def spherical_cap_volume(radius: _M, height: _M) -> _Result: ...
@overload
def spherical_cap_volume_f32(radius: _F, height: _F) -> _F: ...
@overload
def spherical_cap_volume_f32(radius: _M, height: _M) -> _Result: ...
def grid_volume(heights: _Heights, columns: int, dx: _F, dy: _F, datum: _F) -> _F: ...
def grid_volume_f32(heights: _Heights, columns: int, dx: _F, dy: _F, datum: _F) -> _F: ...
def truncated_prism_volume(vertices: _Points, heights: _Heights) -> _F: ...
def truncated_prism_volume_f32(vertices: _Points, heights: _Heights) -> _F: ...

__all__ += ["FiniteOverhang", "ShadowAngles", "SpiralStairLayout", "StairCheck", "StairLayout"]
__all__ += ["StairLimits", "average_end_area_volume", "average_end_area_volume_f32"]
__all__ += ["cone_frustum_volume", "cone_frustum_volume_f32", "fin_shade", "fin_shade_f32"]
__all__ += ["finite_overhang_shade", "finite_overhang_shade_f32", "frustum_volume"]
__all__ += ["frustum_volume_f32", "grid_volume", "grid_volume_f32", "overhang_projection"]
__all__ += ["overhang_projection_f32", "overhang_shade", "overhang_shade_f32", "prismoidal_volume"]
__all__ += ["prismoidal_volume_f32", "shadow_angles", "shadow_angles_f32", "spherical_cap_volume"]
__all__ += ["spherical_cap_volume_f32", "spiral_stair_layout", "spiral_stair_layout_f32"]
__all__ += ["stair_check", "stair_check_f32", "stair_layout", "stair_layout_f32"]
__all__ += ["RoofAreas", "RoofKind", "StairDesign", "roof_areas", "roof_areas_f32"]
__all__ += ["stair_design", "stair_design_f32"]
__all__ += ["truncated_prism_volume", "truncated_prism_volume_f32"]

@dataclass(frozen=True)
class WinderTread:
    narrow_width: _F
    walkline_width: _F
    wide_width: _F
    area: _F

@dataclass(frozen=True)
class FlightClearance:
    vertical: _F
    normal: _F

@dataclass(frozen=True)
class LandingLayout:
    risers: int
    flights: int
    landings: int
    risers_longest: int
    risers_shortest: int
    riser: _F
    landing_height: _F
    total_run: _F

@dataclass(frozen=True)
class RafterCuts:
    backing_a: _F
    backing_b: _F
    side_cut_a: _F
    side_cut_b: _F

@dataclass(frozen=True)
class WindowGrid:
    window_width: _F
    window_height: _F
    spacing_x: _F
    spacing_y: _F
    columns: int
    rows: int

@dataclass(frozen=True)
class RafterGroup:
    kind: int
    count: int
    length: _F

@dataclass(frozen=True)
class WindowGridShade:
    cells: tuple[_F, ...]
    total: _F

@overload
def winder_tread(
    angle: _F, inner_distance: _F, stair_width: _F, walkline_distance: _F
) -> WinderTread: ...
@overload
def winder_tread(
    angle: _M, inner_distance: _M, stair_width: _M, walkline_distance: _M
) -> _Result: ...
@overload
def winder_tread_f32(
    angle: _F, inner_distance: _F, stair_width: _F, walkline_distance: _F
) -> WinderTread: ...
@overload
def winder_tread_f32(
    angle: _M, inner_distance: _M, stair_width: _M, walkline_distance: _M
) -> _Result: ...
@overload
def flight_clear_height(
    total_rise: _F, total_run: _F, opening_start: _F, opening_height: _F
) -> FlightClearance: ...
@overload
def flight_clear_height(
    total_rise: _M, total_run: _M, opening_start: _M, opening_height: _M
) -> _Result: ...
@overload
def flight_clear_height_f32(
    total_rise: _F, total_run: _F, opening_start: _F, opening_height: _F
) -> FlightClearance: ...
@overload
def flight_clear_height_f32(
    total_rise: _M, total_run: _M, opening_start: _M, opening_height: _M
) -> _Result: ...
@overload
def winder_clear_height(turn: _F, winder_rise: _F, opening_angle: _F, opening_height: _F) -> _F: ...
@overload
def winder_clear_height(
    turn: _M, winder_rise: _M, opening_angle: _M, opening_height: _M
) -> _Result: ...
@overload
def winder_clear_height_f32(
    turn: _F, winder_rise: _F, opening_angle: _F, opening_height: _F
) -> _F: ...
@overload
def winder_clear_height_f32(
    turn: _M, winder_rise: _M, opening_angle: _M, opening_height: _M
) -> _Result: ...
@overload
def headroom_opening_start(
    total_rise: _F, total_run: _F, opening_height: _F, min_clear: _F
) -> _F: ...
@overload
def headroom_opening_start(
    total_rise: _M, total_run: _M, opening_height: _M, min_clear: _M
) -> _Result: ...
@overload
def headroom_opening_start_f32(
    total_rise: _F, total_run: _F, opening_height: _F, min_clear: _F
) -> _F: ...
@overload
def headroom_opening_start_f32(
    total_rise: _M, total_run: _M, opening_height: _M, min_clear: _M
) -> _Result: ...
@overload
def stair_landings(
    total_rise: _F, max_riser: _F, max_flight_rise: _F, tread_depth: _F, landing_depth: _F
) -> LandingLayout: ...
@overload
def stair_landings(
    total_rise: _M, max_riser: _M, max_flight_rise: _M, tread_depth: _M, landing_depth: _M
) -> _Result: ...
@overload
def stair_landings_f32(
    total_rise: _F, max_riser: _F, max_flight_rise: _F, tread_depth: _F, landing_depth: _F
) -> LandingLayout: ...
@overload
def stair_landings_f32(
    total_rise: _M, max_riser: _M, max_flight_rise: _M, tread_depth: _M, landing_depth: _M
) -> _Result: ...
@overload
def rafter_cuts(pitch_a: _F, pitch_b: _F) -> RafterCuts: ...
@overload
def rafter_cuts(pitch_a: _M, pitch_b: _M) -> _Result: ...
@overload
def rafter_cuts_f32(pitch_a: _F, pitch_b: _F) -> RafterCuts: ...
@overload
def rafter_cuts_f32(pitch_a: _M, pitch_b: _M) -> _Result: ...
def hip_roof_framing(length: _F, width: _F, pitch: _F, spacing: _F) -> list[RafterGroup]: ...
def hip_roof_framing_f32(length: _F, width: _F, pitch: _F, spacing: _F) -> list[RafterGroup]: ...
@overload
def overhang_fins_shade(
    overhang: FiniteOverhang,
    fin_projection: _F,
    width: _F,
    height: _F,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> _F: ...
@overload
def overhang_fins_shade(
    overhang: object,
    fin_projection: _M,
    width: _M,
    height: _M,
    vertical_angle: _M,
    horizontal_angle: _M,
) -> _Result: ...
@overload
def overhang_fins_shade_f32(
    overhang: FiniteOverhang,
    fin_projection: _F,
    width: _F,
    height: _F,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> _F: ...
@overload
def overhang_fins_shade_f32(
    overhang: object,
    fin_projection: _M,
    width: _M,
    height: _M,
    vertical_angle: _M,
    horizontal_angle: _M,
) -> _Result: ...
def window_grid_shade(
    overhang: FiniteOverhang,
    fin_projection: _F,
    grid: WindowGrid,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> WindowGridShade: ...
def window_grid_shade_f32(
    overhang: FiniteOverhang,
    fin_projection: _F,
    grid: WindowGrid,
    vertical_angle: _F,
    horizontal_angle: _F,
) -> WindowGridShade: ...

__all__ += [
    "FlightClearance",
    "LandingLayout",
    "RafterCuts",
    "RafterGroup",
    "WinderTread",
    "WindowGrid",
    "WindowGridShade",
    "flight_clear_height",
    "flight_clear_height_f32",
    "headroom_opening_start",
    "headroom_opening_start_f32",
    "hip_roof_framing",
    "hip_roof_framing_f32",
    "overhang_fins_shade",
    "overhang_fins_shade_f32",
    "rafter_cuts",
    "rafter_cuts_f32",
    "stair_landings",
    "stair_landings_f32",
    "winder_clear_height",
    "winder_clear_height_f32",
    "winder_tread",
    "winder_tread_f32",
    "window_grid_shade",
    "window_grid_shade_f32",
]
