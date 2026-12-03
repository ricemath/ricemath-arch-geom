# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import dataclasses
import inspect
from itertools import chain
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence

_TRIANGLE = 3
_RINGS = {"vertices", "outer"}


def _dataclass(name: str, fields: tuple[tuple[str, str], ...]) -> type:
    types = {"d": float, "u": int, "i": bool}
    return dataclasses.make_dataclass(
        name,
        [(field, types[kind]) for field, kind in fields],
        frozen=True,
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

_STRUCTS = dict(_native.STRUCTS) | {
    "shadow_angles_result": (("horizontal", "d"), ("vertical", "d"), ("facing", "i")),
    "stair_layout_result": (
        ("risers", "u"),
        ("riser", "d"),
        ("treads", "u"),
        ("total_run", "d"),
        ("angle", "d"),
        ("nosing_line", "d"),
        ("step_sum", "d"),
    ),
    "stair_check_result": (
        ("riser_ok", "i"),
        ("tread_ok", "i"),
        ("step_sum_ok", "i"),
        ("all_ok", "i"),
    ),
    "spiral_stair_layout_result": (
        ("risers", "u"),
        ("riser", "d"),
        ("treads", "u"),
        ("tread_angle", "d"),
        ("walkline_tread", "d"),
        ("walkline_angle", "d"),
        ("rise_per_turn", "d"),
    ),
    "stair_limits": (
        ("riser_min", "d"),
        ("riser_max", "d"),
        ("tread_min", "d"),
        ("tread_max", "d"),
        ("step_sum_min", "d"),
        ("step_sum_max", "d"),
    ),
    "finite_overhang": (("projection", "d"), ("gap", "d"), ("left", "d"), ("right", "d")),
}
_CTYPES = {}
for _kind, _fields in _STRUCTS.items():
    for _single in (False, True):
        _scalar = ctypes.c_float if _single else ctypes.c_double
        _types = {"d": _scalar, "u": ctypes.c_uint32, "i": ctypes.c_int32}
        _CTYPES[_kind, _single] = type(
            _kind,
            (ctypes.Structure,),
            {"_fields_": [(f, _types[k]) for f, k in _fields]},
        )
ShadowAngles = _dataclass("ShadowAngles", _STRUCTS["shadow_angles_result"])
StairLayout = _dataclass("StairLayout", _STRUCTS["stair_layout_result"])
StairCheck = _dataclass("StairCheck", _STRUCTS["stair_check_result"])
SpiralStairLayout = _dataclass("SpiralStairLayout", _STRUCTS["spiral_stair_layout_result"])
StairLimits = _dataclass("StairLimits", _STRUCTS["stair_limits"])
FiniteOverhang = _dataclass("FiniteOverhang", _STRUCTS["finite_overhang"])
_RESULTS.update(
    {
        "shadow_angles_result": ShadowAngles,
        "stair_layout_result": StairLayout,
        "stair_check_result": StairCheck,
        "spiral_stair_layout_result": SpiralStairLayout,
    },
)

PART2 = (
    ("shadow_angles", ("altitude", "azimuth", "wall_azimuth"), "Geometry for shadow angles."),
    (
        "overhang_shade",
        ("projection", "gap", "height", "vertical_angle"),
        "Geometry for overhang shade.",
    ),
    (
        "overhang_projection",
        ("gap", "height", "vertical_angle", "fraction"),
        "Geometry for overhang projection.",
    ),
    ("fin_shade", ("projection", "gap", "width", "horizontal_angle"), "Geometry for fin shade."),
    (
        "finite_overhang_shade",
        ("overhang", "width", "height", "vertical_angle", "horizontal_angle"),
        "Geometry for finite overhang shade.",
    ),
    ("stair_layout", ("total_rise", "max_riser", "tread"), "Geometry for stair layout."),
    ("stair_check", ("riser", "tread", "limits"), "Geometry for stair check."),
    (
        "spiral_stair_layout",
        ("total_rise", "max_riser", "turn", "walkline_radius"),
        "Geometry for spiral stair layout.",
    ),
    ("prismoidal_volume", ("a1", "am", "a2", "length"), "Geometry for prismoidal volume."),
    ("average_end_area_volume", ("a1", "a2", "length"), "Geometry for average end area volume."),
    ("frustum_volume", ("a1", "a2", "height"), "Geometry for frustum volume."),
    ("cone_frustum_volume", ("r1", "r2", "height"), "Geometry for cone frustum volume."),
    ("spherical_cap_volume", ("radius", "height"), "Geometry for spherical cap volume."),
    ("grid_volume", ("heights", "columns", "dx", "dy", "datum"), "Geometry for grid volume."),
    ("truncated_prism_volume", ("vertices", "heights"), "Geometry for truncated prism volume."),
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

for _name, _params, _doc in PART2:
    _kinds = []
    for _param in _params:
        _kinds.extend(
            ("arr", "len")
            if _param == "heights" and _name == "grid_volume"
            else ("arr",)
            if _param in {"vertices", "heights"}
            else ("len",)
            if _param == "columns"
            else (_param,)
            if _param in {"overhang", "limits"}
            else ("val",),
        )
    _PROTOTYPES[_name] = (
        tuple(_kinds),
        {
            "shadow_angles": "shadow_angles_result",
            "stair_layout": "stair_layout_result",
            "stair_check": "stair_check_result",
            "spiral_stair_layout": "spiral_stair_layout_result",
        }.get(_name, "scalar"),
    )


def _ring(
    scalar: type[ctypes.c_float | ctypes.c_double],
    points: Iterable[Sequence[float]],
) -> tuple[Any, int]:
    flat = list(chain.from_iterable(points))
    return (scalar * len(flat))(*flat), len(flat) // 2


def _arguments(
    params: tuple[str, ...],
    values: tuple[Any, ...],
    scalar: type[ctypes.c_float | ctypes.c_double],
    function_name: str,
) -> list[Any]:
    arguments: list[Any] = []
    for name, value in zip(params, values, strict=True):
        if name in _RINGS:
            array, count = _ring(scalar, value)
            if function_name == "truncated_prism_volume":
                if count != _TRIANGLE or len(array) != 2 * _TRIANGLE:
                    message = "vertices must contain three coordinate pairs"
                    raise ValueError(message)
                arguments.append(array)
            else:
                arguments += [array, count]
        elif name == "holes":
            rings = [_ring(scalar, ring) for ring in value]
            pointers = (ctypes.POINTER(scalar) * len(rings))(
                *(ctypes.cast(array, ctypes.POINTER(scalar)) for array, _ in rings),
            )
            lengths = (ctypes.c_size_t * len(rings))(*(count for _, count in rings))
            arguments += [pointers, lengths, len(rings)]
        elif name == "heights":
            if function_name == "truncated_prism_volume" and len(value) != _TRIANGLE:
                message = "heights must contain three values"
                raise ValueError(message)
            array = (scalar * len(value))(*value)
            arguments += [array, len(value)] if function_name == "grid_volume" else [array]
        elif name in {"limits", "overhang"}:
            kind = "stair_limits" if name == "limits" else "finite_overhang"
            arguments.append(
                ctypes.byref(
                    _CTYPES[kind, scalar is ctypes.c_float](
                        *(getattr(value, f) for f, _ in _STRUCTS[kind]),
                    ),
                ),
            )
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
    out_type = (
        scalar
        if out_kind == "scalar"
        else (
            _CTYPES[out_kind, single]
            if name in {row[0] for row in PART2}
            else _native.result_struct(out_kind, single=single)
        )
    )
    function = getattr(_native.LIB, f"rm_archgeom_{name}" + ("_f32" if single else ""))
    types = {
        "val": scalar,
        "arr": ctypes.POINTER(scalar),
        "len": ctypes.c_size_t,
        "limits": ctypes.POINTER(_CTYPES["stair_limits", single]),
        "overhang": ctypes.POINTER(_CTYPES["finite_overhang", single]),
    }
    if name in {row[0] for row in PART2}:
        function.restype = ctypes.c_int32
        function.argtypes = [
            *(types[k] for k in kinds),
            ctypes.POINTER(out_type),
            ctypes.POINTER(_native.Detail),
        ]
    result_class = _RESULTS.get(out_kind)

    def call(*args: object, **kwargs: object) -> object:
        bound = call.__signature__.bind(*args, **kwargs).arguments  # type: ignore[attr-defined]
        out, detail = out_type(), _native.Detail()
        code = function(
            *_arguments(params, tuple(bound[p] for p in params), scalar, name),
            ctypes.byref(out),
            ctypes.byref(detail),
        )
        check(code, detail)
        if result_class is None:
            return out.value
        return result_class(
            **{
                f: (bool(getattr(out, f)) if kind == "i" else getattr(out, f))
                for f, kind in _STRUCTS[out_kind]
            },
        )

    call.__name__ = call.__qualname__ = name + ("_f32" if single else "")
    call.__doc__ = doc + (" Single precision." if single else "")
    call.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    return call


FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _name, _params, _doc in (*TABLE, *PART2):
    for _single in (False, True):
        _function = _make(_name, _params, _doc, single=_single)
        FUNCTIONS[_function.__name__] = _function
