# Copyright (c) 2026 Kevin J. Rice
"""Python bindings of ricemath-arch-geom: the compiled pyo3 module, else the ctypes layer.

`import pyrmatharchgeom` imports `pyrmatharchgeom._native_pyo3` when it is present.
Each public function that the pyo3 module has comes from it; the other functions come from the
ctypes layer over the C library. With no pyo3 module, every function comes from the ctypes layer.
The public names, the signatures and the error classes are the same in both cases.
"""

from __future__ import annotations

import functools
import importlib
from typing import TYPE_CHECKING, TypeVar, cast

from . import _errors
from ._buffers import (
    WindowGridShade,
    hip_roof_framing,
    hip_roof_framing_f32,
    window_grid_shade,
    window_grid_shade_f32,
)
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
    FlightClearance,
    HipValley,
    LandingLayout,
    PolygonProps,
    RafterCuts,
    RafterGroup,
    RampCheck,
    RampLayout,
    RoofAreas,
    RoofKind,
    ShadowAngles,
    SpiralStairLayout,
    StairCheck,
    StairDesign,
    StairLayout,
    StairLimits,
    WinderTread,
    WindowGrid,
    pair,
    result_class,
)
from ._native import LIB, LibraryNotFoundError
from ._number_forms import _apply
from ._uncertain import IN_SCOPE, NearLimitWarning, wrap

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

F = TypeVar("F", bound="Callable[..., object]")

_pyo3_module: ModuleType | None
try:
    # The compiled module is optional: a source checkout has only its stub, so import it by name.
    _pyo3_module = importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _pyo3_module = None

NATIVE_PYO3: ModuleType | None = _pyo3_module
"""The compiled module `pyrmatharchgeom._native_pyo3`, or None when the ctypes layer is in use."""


def _public_error(error: BaseException) -> BaseException:
    """Return the error of `_errors` with the class name, attributes and message of `error`."""
    cls = getattr(_errors, type(error).__name__, _errors.UnknownError)
    public = cls.__new__(cls)
    public.args = error.args
    vars(public).update(vars(error))
    return public


def _from_pyo3(name: str, fallback: F) -> F:
    """Return the pyo3 function `name`, raising `_errors` classes, else the ctypes `fallback`."""
    if NATIVE_PYO3 is None or not hasattr(NATIVE_PYO3, name):
        return fallback
    function = getattr(NATIVE_PYO3, name)
    native_error = NATIVE_PYO3.ArchGeomError

    @functools.wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except native_error as error:
            raise _public_error(error) from None

    return cast("F", call)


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

shadow_angles, shadow_angles_f32 = pair("shadow_angles")
overhang_shade, overhang_shade_f32 = pair("overhang_shade")
overhang_projection, overhang_projection_f32 = pair("overhang_projection")
fin_shade, fin_shade_f32 = pair("fin_shade")
finite_overhang_shade, finite_overhang_shade_f32 = pair("finite_overhang_shade")
stair_layout, stair_layout_f32 = pair("stair_layout")
stair_check, stair_check_f32 = pair("stair_check")
spiral_stair_layout, spiral_stair_layout_f32 = pair("spiral_stair_layout")
prismoidal_volume, prismoidal_volume_f32 = pair("prismoidal_volume")
average_end_area_volume, average_end_area_volume_f32 = pair("average_end_area_volume")
frustum_volume, frustum_volume_f32 = pair("frustum_volume")
cone_frustum_volume, cone_frustum_volume_f32 = pair("cone_frustum_volume")
spherical_cap_volume, spherical_cap_volume_f32 = pair("spherical_cap_volume")
grid_volume, grid_volume_f32 = pair("grid_volume")
winder_tread, winder_tread_f32 = pair("winder_tread")
flight_clear_height, flight_clear_height_f32 = pair("flight_clear_height")
winder_clear_height, winder_clear_height_f32 = pair("winder_clear_height")
headroom_opening_start, headroom_opening_start_f32 = pair("headroom_opening_start")
stair_landings, stair_landings_f32 = pair("stair_landings")
rafter_cuts, rafter_cuts_f32 = pair("rafter_cuts")
overhang_fins_shade, overhang_fins_shade_f32 = pair("overhang_fins_shade")
truncated_prism_volume, truncated_prism_volume_f32 = pair("truncated_prism_volume")
stair_design, stair_design_f32 = pair("stair_design")
roof_areas, roof_areas_f32 = pair("roof_areas")

pitch_angle = _from_pyo3("pitch_angle", pitch_angle)
pitch_angle_f32 = _from_pyo3("pitch_angle_f32", pitch_angle_f32)
pitch_from_angle = _from_pyo3("pitch_from_angle", pitch_from_angle)
pitch_from_angle_f32 = _from_pyo3("pitch_from_angle_f32", pitch_from_angle_f32)
slope_factor = _from_pyo3("slope_factor", slope_factor)
slope_factor_f32 = _from_pyo3("slope_factor_f32", slope_factor_f32)
rafter_length = _from_pyo3("rafter_length", rafter_length)
rafter_length_f32 = _from_pyo3("rafter_length_f32", rafter_length_f32)

for _name in sorted(IN_SCOPE):
    _cls = result_class(_name)
    globals()[_name] = wrap(_name, globals()[_name], single=False, cls=_cls)
    globals()[_name + "_f32"] = wrap(_name, globals()[_name + "_f32"], single=True, cls=_cls)

_apply(globals())

__all__ = [
    "ArcSegment",
    "ArchGeomError",
    "CurvedRampSlopes",
    "FiniteOverhang",
    "FlightClearance",
    "HipValley",
    "InvalidInputError",
    "LandingLayout",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NotFiniteError",
    "NullPointerError",
    "PanicError",
    "PolygonProps",
    "RafterCuts",
    "RafterGroup",
    "RampCheck",
    "RampLayout",
    "RoofAreas",
    "RoofKind",
    "ShadowAngles",
    "SpiralStairLayout",
    "StairCheck",
    "StairDesign",
    "StairLayout",
    "StairLimits",
    "UnknownError",
    "WinderTread",
    "WindowGrid",
    "WindowGridShade",
    "arc_from_chord_rise",
    "arc_from_chord_rise_f32",
    "arc_from_radius_angle",
    "arc_from_radius_angle_f32",
    "average_end_area_volume",
    "average_end_area_volume_f32",
    "cone_frustum_volume",
    "cone_frustum_volume_f32",
    "curved_ramp_slopes",
    "curved_ramp_slopes_f32",
    "fin_shade",
    "fin_shade_f32",
    "finite_overhang_shade",
    "finite_overhang_shade_f32",
    "flight_clear_height",
    "flight_clear_height_f32",
    "frustum_volume",
    "frustum_volume_f32",
    "gable_end_area",
    "gable_end_area_f32",
    "grid_volume",
    "grid_volume_f32",
    "headroom_opening_start",
    "headroom_opening_start_f32",
    "hip_roof_framing",
    "hip_roof_framing_f32",
    "hip_valley",
    "hip_valley_at_corner",
    "hip_valley_at_corner_f32",
    "hip_valley_f32",
    "overhang_fins_shade",
    "overhang_fins_shade_f32",
    "overhang_projection",
    "overhang_projection_f32",
    "overhang_shade",
    "overhang_shade_f32",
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
    "prismoidal_volume",
    "prismoidal_volume_f32",
    "rafter_cuts",
    "rafter_cuts_f32",
    "rafter_length",
    "rafter_length_f32",
    "ramp_check",
    "ramp_check_f32",
    "ramp_layout",
    "ramp_layout_f32",
    "resultant_slope",
    "resultant_slope_f32",
    "roof_areas",
    "roof_areas_f32",
    "roof_surface_area",
    "roof_surface_area_f32",
    "shadow_angles",
    "shadow_angles_f32",
    "slope_factor",
    "slope_factor_f32",
    "spherical_cap_volume",
    "spherical_cap_volume_f32",
    "spiral_stair_layout",
    "spiral_stair_layout_f32",
    "stair_check",
    "stair_check_f32",
    "stair_design",
    "stair_design_f32",
    "stair_landings",
    "stair_landings_f32",
    "stair_layout",
    "stair_layout_f32",
    "truncated_prism_volume",
    "truncated_prism_volume_f32",
    "winder_clear_height",
    "winder_clear_height_f32",
    "winder_tread",
    "winder_tread_f32",
    "window_grid_shade",
    "window_grid_shade_f32",
]
