# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import dataclasses
import enum
import inspect
from itertools import chain
from typing import TYPE_CHECKING, Any, cast

from . import _native
from ._errors import check
from ._native import _CLASSES, _argtypes, _floats, _struct

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence

_TRIANGLE = 3
_RINGS = {"vertices", "outer"}


def _dataclass(name: str, fields: tuple[tuple[str, str], ...], doc: str = "") -> type:
    types = {"d": float, "u": int, "i": bool}
    return dataclasses.make_dataclass(
        name,
        [(field, types[kind]) for field, kind in fields],
        frozen=True,
        namespace={"__doc__": doc} if doc else None,
    )


HipValley = _dataclass("HipValley", _native.STRUCTS["hip_valley_result"])
ArcSegment = _dataclass("ArcSegment", _native.STRUCTS["arc_segment"])
PolygonProps = _dataclass("PolygonProps", _native.STRUCTS["polygon_props_result"])
CurvedRampSlopes = _dataclass("CurvedRampSlopes", _native.STRUCTS["curved_ramp_slopes_result"])
RampLayout = _dataclass("RampLayout", _native.STRUCTS["ramp_layout_result"])
RampCheck = _dataclass("RampCheck", _native.STRUCTS["ramp_check_result"])
_RESULTS = {
    "hip_valley_result": HipValley,
    "arc_segment": ArcSegment,
    "polygon_props_result": PolygonProps,
    "curved_ramp_slopes_result": CurvedRampSlopes,
    "ramp_layout_result": RampLayout,
    "ramp_check_result": RampCheck,
}

_STAIR_PREFIX = (("risers", "u"), ("riser", "d"), ("treads", "u"))
_STRUCTS = {
    "shadow_angles_result": (("horizontal", "d"), ("vertical", "d"), ("facing", "i")),
    "stair_layout_result": (
        *_STAIR_PREFIX,
        *_floats("total_run", "angle", "nosing_line", "step_sum"),
    ),
    "stair_check_result": tuple(
        (f, "i") for f in ("riser_ok", "tread_ok", "step_sum_ok", "all_ok")
    ),
    "spiral_stair_layout_result": (
        *_STAIR_PREFIX,
        *_floats("tread_angle", "walkline_tread", "walkline_angle", "rise_per_turn"),
    ),
    "stair_limits": _floats(
        *(f"{name}_{bound}" for name in ("riser", "tread", "step_sum") for bound in ("min", "max")),
    ),
    "finite_overhang": _floats("projection", "gap", "left", "right"),
    "winder_tread_result": _floats("narrow_width", "walkline_width", "wide_width", "area"),
    "flight_clearance_result": _floats("vertical", "normal"),
    "landing_layout_result": (
        ("risers", "u"),
        ("flights", "u"),
        ("landings", "u"),
        ("risers_longest", "u"),
        ("risers_shortest", "u"),
        *_floats("riser", "landing_height", "total_run"),
    ),
    "rafter_cuts_result": _floats("backing_a", "backing_b", "side_cut_a", "side_cut_b"),
    "window_grid": (
        *_floats("window_width", "window_height", "spacing_x", "spacing_y"),
        ("columns", "u"),
        ("rows", "u"),
    ),
    "rafter_group": (("kind", "u"), ("count", "u"), ("length", "d")),
    "stair_design_result": (
        *_STAIR_PREFIX,
        *_floats("total_run", "angle", "nosing_line", "step_sum"),
        *((f, "i") for f in ("riser_ok", "tread_ok", "step_sum_ok", "all_ok")),
        ("opening_start", "d"),
        ("has_opening_start", "i"),
    ),
    "roof_areas_result": _floats(
        "plan_area",
        "roof_area",
        "eave_length",
        "ridge_length",
        "rake_length",
        "hip_length",
        "gable_wall_area",
        "rise",
        "rafter_length",
    ),
}
_native.STRUCTS.update(_STRUCTS)
_CLASSES.update({(k, s): _struct(k, single=s) for k in _STRUCTS for s in (False, True)})
ShadowAngles = _dataclass("ShadowAngles", _STRUCTS["shadow_angles_result"])
StairLayout = _dataclass("StairLayout", _STRUCTS["stair_layout_result"])
StairCheck = _dataclass("StairCheck", _STRUCTS["stair_check_result"])
SpiralStairLayout = _dataclass("SpiralStairLayout", _STRUCTS["spiral_stair_layout_result"])
StairLimits = _dataclass("StairLimits", _STRUCTS["stair_limits"])
FiniteOverhang = _dataclass("FiniteOverhang", _STRUCTS["finite_overhang"])
WinderTread = _dataclass("WinderTread", _STRUCTS["winder_tread_result"])
FlightClearance = _dataclass("FlightClearance", _STRUCTS["flight_clearance_result"])
LandingLayout = _dataclass("LandingLayout", _STRUCTS["landing_layout_result"])
RafterCuts = _dataclass("RafterCuts", _STRUCTS["rafter_cuts_result"])
WindowGrid = _dataclass("WindowGrid", _STRUCTS["window_grid"])
RafterGroup = _dataclass("RafterGroup", _STRUCTS["rafter_group"])


RoofKind = enum.IntEnum("RoofKind", {"GABLE": 0, "HIP": 1})


_STAIR_DOC = """A complete straight stair: the layout, the three checks and the opening.

Lengths use one unit (the caller's); `angle` is in radians. `risers` and `treads` are counts,
`riser`, `total_run`, `nosing_line`, `step_sum` and `opening_start` are lengths. The four flags
are `bool`; `all_ok` is true when the other three are. `opening_start` is the smallest horizontal
distance from the first riser to the opening edge that keeps the clear height, or `None` when the
flight has no tread.

Example: `stair_design(2800, 175, 280, limits, 2500, 2000)` gives `risers` 16, `treads` 15,
`total_run` 4200, `step_sum` 630, `opening_start` 750 and `all_ok` true.
"""
StairDesign = dataclasses.make_dataclass(
    "StairDesign",
    [
        ("risers", int),
        ("riser", float),
        ("treads", int),
        ("total_run", float),
        ("angle", float),
        ("nosing_line", float),
        ("step_sum", float),
        ("riser_ok", bool),
        ("tread_ok", bool),
        ("step_sum_ok", bool),
        ("all_ok", bool),
        ("opening_start", "float | None"),
    ],
    frozen=True,
    namespace={"__doc__": _STAIR_DOC},
)
_ROOF_DOC = """Areas and lengths of a rectangle roof, in one caller unit and its square.

`plan_area` and `roof_area` are areas; `eave_length`, `ridge_length`, `rake_length`,
`hip_length` and `rafter_length` are lengths; `gable_wall_area` is an area; `rise` is a height.
`rake_length` and `gable_wall_area` are 0 for a hip roof; `hip_length` is 0 for a gable roof.

Example: `roof_areas(RoofKind.GABLE, 10, 8, 0.5, 0.5)` gives `plan_area` 99, `roof_area`
110.685364886 and `gable_wall_area` 16.
"""
RoofAreas = _dataclass("RoofAreas", _STRUCTS["roof_areas_result"], _ROOF_DOC)


def _stair_design(out: ctypes.Structure) -> object:
    """Make the record from the C struct: `has_opening_start` gives `None` for an absent start."""
    out = cast("Any", out)
    return StairDesign(
        risers=out.risers,
        riser=out.riser,
        treads=out.treads,
        total_run=out.total_run,
        angle=out.angle,
        nosing_line=out.nosing_line,
        step_sum=out.step_sum,
        riser_ok=bool(out.riser_ok),
        tread_ok=bool(out.tread_ok),
        step_sum_ok=bool(out.step_sum_ok),
        all_ok=bool(out.all_ok),
        opening_start=out.opening_start if out.has_opening_start else None,
    )


_BUILDERS = {"stair_design_result": _stair_design}
_RESULTS.update(
    stair_design_result=StairDesign,
    roof_areas_result=RoofAreas,
    winder_tread_result=WinderTread,
    flight_clearance_result=FlightClearance,
    landing_layout_result=LandingLayout,
    rafter_cuts_result=RafterCuts,
    shadow_angles_result=ShadowAngles,
    stair_layout_result=StairLayout,
    stair_check_result=StairCheck,
    spiral_stair_layout_result=SpiralStairLayout,
)


PART2 = tuple(
    (name, tuple(params.split()), name.replace("_", " ").capitalize() + ".")
    for name, params in (
        ("shadow_angles", "altitude azimuth wall_azimuth"),
        ("overhang_shade", "projection gap height vertical_angle"),
        ("overhang_projection", "gap height vertical_angle fraction"),
        ("fin_shade", "projection gap width horizontal_angle"),
        ("finite_overhang_shade", "overhang width height vertical_angle horizontal_angle"),
        ("stair_layout", "total_rise max_riser tread"),
        ("stair_check", "riser tread limits"),
        ("spiral_stair_layout", "total_rise max_riser turn walkline_radius"),
        ("prismoidal_volume", "a1 am a2 length"),
        ("average_end_area_volume", "a1 a2 length"),
        ("frustum_volume", "a1 a2 height"),
        ("cone_frustum_volume", "r1 r2 height"),
        ("spherical_cap_volume", "radius height"),
        ("grid_volume", "heights columns dx dy datum"),
        ("truncated_prism_volume", "vertices heights"),
    )
)

PART3 = tuple(
    (name, tuple(params.split()), name.replace("_", " ").capitalize() + ".")
    for name, params in (
        ("winder_tread", "angle inner_distance stair_width walkline_distance"),
        ("flight_clear_height", "total_rise total_run opening_start opening_height"),
        ("winder_clear_height", "turn winder_rise opening_angle opening_height"),
        ("headroom_opening_start", "total_rise total_run opening_height min_clear"),
        (
            "stair_landings",
            "total_rise max_riser max_flight_rise tread_depth landing_depth",
        ),
        ("rafter_cuts", "pitch_a pitch_b"),
        (
            "overhang_fins_shade",
            "overhang fin_projection width height vertical_angle horizontal_angle",
        ),
    )
)

# Public function name and the parameter names in C order.
TABLE: tuple[tuple[str, tuple[str, ...], str], ...] = (
    ("pitch_angle", ("rise", "run"), "The angle of a slope, in radians."),
    ("pitch_from_angle", ("angle",), "The pitch from an angle in radians."),
    ("slope_factor", ("pitch",), "The dimensionless slope factor."),
    ("rafter_length", ("run", "pitch"), "The rafter length, in length units."),
    ("arc_from_chord_rise", ("chord", "rise"), "The arc geometry from chord and rise."),
    ("arc_from_radius_angle", ("radius", "angle"), "The arc geometry from radius and angle."),
    ("polygon_props", ("vertices",), "Area, perimeter and centroid of a polygon."),
    (
        "polygon_volume_under_plane",
        ("vertices", "z0", "gx", "gy"),
        "The volume under a plane over a polygon.",
    ),
    (
        "polygon_with_holes_props",
        ("outer", "holes"),
        "Polygon properties of an outer ring minus holes (at most 64).",
    ),
    (
        "curved_ramp_slopes",
        ("rise", "turn", "centre_radius", "width"),
        "The running slopes and centreline length of a curved ramp.",
    ),
    ("resultant_slope", ("running", "cross"), "The resultant of running and cross slopes."),
    (
        "ramp_layout",
        ("total_rise", "max_slope", "max_run_rise", "landing"),
        "A ramp layout, in length units and radians.",
    ),
    (
        "ramp_check",
        ("rise", "run", "max_slope", "max_run_rise"),
        "Checks a ramp against the limits that the caller gives.",
    ),
    ("hip_valley", ("rise", "pitch_a", "pitch_b"), "The hip or valley geometry at a right corner."),
    (
        "hip_valley_at_corner",
        ("rise", "pitch_a", "pitch_b", "corner"),
        "The hip or valley geometry at a corner angle in radians.",
    ),
    ("roof_surface_area", ("plan_area", "pitch"), "The roof area, in squared length units."),
    ("gable_end_area", ("span", "pitch"), "The gable area, in squared length units."),
)
_PROTOTYPES = {name: (kinds, out) for name, kinds, out in _native.PROTOTYPES}

_PARAM_KINDS: dict[str, str] = dict.fromkeys(("vertices", "heights", "overhang", "limits"), "arr")
_PARAM_KINDS["columns"] = "len"
_OUTS = {
    "flight_clear_height": "flight_clearance_result",
    "stair_landings": "landing_layout_result",
}
for _name, _params, _doc in (*PART2, *PART3):
    _kinds = tuple(_PARAM_KINDS.get(p, "val") for p in _params)
    if _name == "grid_volume":
        _kinds = ("arr", "len", *_kinds[1:])
    _out = _OUTS.get(_name, _name + "_result")
    _PROTOTYPES[_name] = (_kinds, _out if _out in _STRUCTS else "scalar")

_PROTOTYPES["stair_design"] = (("val", "val", "val", "arr", "val", "val"), "stair_design_result")
_PROTOTYPES["roof_areas"] = (("int", "val", "val", "val", "val"), "roof_areas_result")
_PARAM_KINDS["kind"] = "int"
_native.PROTOTYPES = tuple((n, k, o) for n, (k, o) in _PROTOTYPES.items())


def _ring(
    scalar: type[ctypes.c_float | ctypes.c_double],
    points: Iterable[Sequence[float]],
) -> tuple[Any, int]:
    flat = list(chain.from_iterable(points))
    try:
        return (scalar * len(flat))(*flat), len(flat) // 2
    except TypeError:
        if any(hasattr(v, "nominal") and hasattr(v, "std_dev") for v in flat):
            message = "array elements must be plain numbers: uncertain values are not accepted"
            raise TypeError(message) from None
        raise


def _holes(scalar: type[ctypes.c_float | ctypes.c_double], value: object) -> list[Any]:
    rings = [_ring(scalar, ring) for ring in cast("Any", value)]
    pointers = (ctypes.POINTER(scalar) * len(rings))(
        *(ctypes.cast(array, ctypes.POINTER(scalar)) for array, _ in rings),
    )
    lengths = (ctypes.c_size_t * len(rings))(*(count for _, count in rings))
    return [pointers, lengths, len(rings)]


def _record_pointer(
    name: str,
    value: object,
    scalar: type[ctypes.c_float | ctypes.c_double],
) -> object:
    kind = "stair_limits" if name == "limits" else "finite_overhang"
    native_type = _native.result_struct(kind, single=scalar is ctypes.c_float)
    native_value = native_type(*dataclasses.astuple(cast("Any", value)))
    return ctypes.cast(ctypes.pointer(native_value), ctypes.POINTER(scalar))


def _arguments(
    params: tuple[str, ...],
    values: tuple[Any, ...],
    scalar: type[ctypes.c_float | ctypes.c_double],
    function_name: str,
) -> list[Any]:
    arguments: list[Any] = []
    triangle = function_name == "truncated_prism_volume"
    for name, value in zip(params, values, strict=True):
        if name in _RINGS:
            array, count = _ring(scalar, value)
            if triangle and len(array) != 2 * _TRIANGLE:
                message = "vertices must contain three coordinate pairs"
                raise ValueError(message)
            arguments += [array] if triangle else [array, count]
        elif name == "holes":
            arguments += _holes(scalar, value)
        elif name == "heights":
            if triangle and len(value) != _TRIANGLE:
                message = "heights must contain three values"
                raise ValueError(message)
            array = (scalar * len(value))(*value)
            arguments += [array, len(value)] if function_name == "grid_volume" else [array]
        elif name == "limits" or (name == "overhang" and function_name != "roof_areas"):
            arguments.append(_record_pointer(name, value, scalar))
        elif name == "kind":
            arguments.append(int(value))
        else:
            arguments.append(value if name == "columns" else float(value))
    return arguments


def _make(
    name: str,
    params: tuple[str, ...],
    doc: str,
    *,
    single: bool,
) -> Callable[..., Any]:
    scalar = ctypes.c_float if single else ctypes.c_double
    kinds, out_kind = _PROTOTYPES[name]
    out_type = scalar if out_kind == "scalar" else _native.result_struct(out_kind, single=single)
    function = getattr(_native.LIB, f"rm_archgeom_{name}" + ("_f32" if single else ""))
    function.restype = ctypes.c_int32
    function.argtypes = _argtypes(kinds, out_kind, single=single)
    result_class = _RESULTS.get(out_kind)

    def call(*args: object, **kwargs: object) -> object:
        bound = call.__signature__.bind(*args, **kwargs).arguments  # type: ignore[attr-defined]
        out: Any = out_type()
        detail = _native.Detail()
        code = function(
            *_arguments(params, tuple(bound[p] for p in params), scalar, name),
            ctypes.byref(out),
            ctypes.byref(detail),
        )
        check(code, detail)
        if result_class is None:
            return out.value
        if out_kind in _BUILDERS:
            return _BUILDERS[out_kind](out)
        return result_class(
            **{
                f: (bool(getattr(out, f)) if kind == "i" else getattr(out, f))
                for f, kind in _native.STRUCTS[out_kind]
            },
        )

    full_name = name + ("_f32" if single else "")
    for attribute, value in (
        ("__name__", full_name),
        ("__qualname__", full_name),
        ("__doc__", doc + _single_note(doc, single=single)),
    ):
        setattr(call, attribute, value)
    call.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    return call


def _single_note(doc: str, *, single: bool) -> str:
    """Give the note that marks the single-precision twin."""
    if not single:
        return ""
    return "\n\nSingle precision." if "\n" in doc else " Single precision."


PART4 = (
    (
        "stair_design",
        ("total_rise", "max_riser", "tread", "limits", "opening_height", "min_clear"),
        (
            "A complete straight stair: layout, three checks and the opening start.\n\n"
            "Lengths use one unit, angles are radians. `limits` is a `StairLimits`. The\n"
            "result is a `StairDesign`; its `opening_start` is `None` when the flight has\n"
            "no tread. The inputs are plain numbers: for a measured input use\n"
            "`stair_layout_u`.\n\n"
            "Example: `stair_design(2800, 175, 280, limits, 2500, 2000).risers` is 16."
        ),
    ),
    (
        "roof_areas",
        ("kind", "length", "width", "pitch", "overhang"),
        (
            "Areas and lengths of a rectangle house roof, in one record.\n\n"
            "`kind` is a `RoofKind`. `length`, `width` and `overhang` use one unit; `pitch`\n"
            "is rise over run. The result is a `RoofAreas`. The inputs are plain numbers:\n"
            "for a measured input use `roof_surface_area_u` and `gable_end_area_u`.\n\n"
            "Example: `roof_areas(RoofKind.GABLE, 10, 8, 0.5, 0.5).plan_area` is 99."
        ),
    ),
)
FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _name, _params, _doc in (*TABLE, *PART2, *PART3, *PART4):
    for _single in (False, True):
        _function = _make(_name, _params, _doc, single=_single)
        FUNCTIONS[_function.__name__] = _function


def pair(name: str) -> tuple[Callable[..., Any], Callable[..., Any]]:
    """Return both native precision wrappers from the existing function factory."""
    return FUNCTIONS[name], FUNCTIONS[name + "_f32"]


def result_class(name: str) -> type | None:
    """Return the result class of the function `name`, or None for a scalar."""
    return _RESULTS.get(_PROTOTYPES[name][1])
