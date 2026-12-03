# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Sequence
from dataclasses import dataclass
from typing import ClassVar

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

def pitch_angle(rise: float, run: float) -> float: ...
def pitch_angle_f32(rise: float, run: float) -> float: ...
def pitch_from_angle(angle: float) -> float: ...
def pitch_from_angle_f32(angle: float) -> float: ...
def slope_factor(pitch: float) -> float: ...
def slope_factor_f32(pitch: float) -> float: ...
def rafter_length(run: float, pitch: float) -> float: ...
def rafter_length_f32(run: float, pitch: float) -> float: ...
def arc_from_chord_rise(chord: float, rise: float) -> ArcSegment: ...
def arc_from_chord_rise_f32(chord: float, rise: float) -> ArcSegment: ...
def arc_from_radius_angle(radius: float, angle: float) -> ArcSegment: ...
def arc_from_radius_angle_f32(radius: float, angle: float) -> ArcSegment: ...
def polygon_props(vertices: Sequence[Sequence[float]]) -> PolygonProps: ...
def polygon_props_f32(vertices: Sequence[Sequence[float]]) -> PolygonProps: ...
def polygon_volume_under_plane(
    vertices: Sequence[Sequence[float]],
    z0: float,
    gx: float,
    gy: float,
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
def curved_ramp_slopes(
    rise: float,
    turn: float,
    centre_radius: float,
    width: float,
) -> CurvedRampSlopes: ...
def curved_ramp_slopes_f32(
    rise: float,
    turn: float,
    centre_radius: float,
    width: float,
) -> CurvedRampSlopes: ...
def resultant_slope(running: float, cross: float) -> float: ...
def resultant_slope_f32(running: float, cross: float) -> float: ...
def ramp_layout(
    total_rise: float,
    max_slope: float,
    max_run_rise: float,
    landing: float,
) -> RampLayout: ...
def ramp_layout_f32(
    total_rise: float,
    max_slope: float,
    max_run_rise: float,
    landing: float,
) -> RampLayout: ...
def ramp_check(rise: float, run: float, max_slope: float, max_run_rise: float) -> RampCheck: ...
def ramp_check_f32(rise: float, run: float, max_slope: float, max_run_rise: float) -> RampCheck: ...
def hip_valley(rise: float, pitch_a: float, pitch_b: float) -> HipValley: ...
def hip_valley_f32(rise: float, pitch_a: float, pitch_b: float) -> HipValley: ...
def hip_valley_at_corner(
    rise: float,
    pitch_a: float,
    pitch_b: float,
    corner: float,
) -> HipValley: ...
def hip_valley_at_corner_f32(
    rise: float,
    pitch_a: float,
    pitch_b: float,
    corner: float,
) -> HipValley: ...
def roof_surface_area(plan_area: float, pitch: float) -> float: ...
def roof_surface_area_f32(plan_area: float, pitch: float) -> float: ...
def gable_end_area(span: float, pitch: float) -> float: ...
def gable_end_area_f32(span: float, pitch: float) -> float: ...
