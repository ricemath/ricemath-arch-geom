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
) -> list[Any]:
    arguments: list[Any] = []
    for name, value in zip(params, values, strict=True):
        if name in _RINGS:
            array, count = _ring(scalar, value)
            arguments += [array, count]
        elif name == "holes":
            rings = [_ring(scalar, ring) for ring in value]
            pointers = (ctypes.POINTER(scalar) * len(rings))(
                *(ctypes.cast(array, ctypes.POINTER(scalar)) for array, _ in rings),
            )
            lengths = (ctypes.c_size_t * len(rings))(*(count for _, count in rings))
            arguments += [pointers, lengths, len(rings)]
        else:
            arguments.append(float(value))
    return arguments


def _make(
    name: str,
    params: tuple[str, ...],
    doc: str,
    *,
    single: bool,
) -> Callable[..., Any]:
    scalar = ctypes.c_float if single else ctypes.c_double
    _, out_kind = _PROTOTYPES[name]
    out_type = scalar if out_kind == "scalar" else _native.result_struct(out_kind, single=single)
    function = getattr(_native.LIB, f"rm_archgeom_{name}" + ("_f32" if single else ""))
    result_class = _RESULTS.get(out_kind)

    def call(*args: object, **kwargs: object) -> object:
        bound = call.__signature__.bind(*args, **kwargs).arguments  # type: ignore[attr-defined]
        out, detail = out_type(), _native.Detail()
        code = function(
            *_arguments(params, tuple(bound[p] for p in params), scalar),
            ctypes.byref(out),
            ctypes.byref(detail),
        )
        check(code, detail)
        if result_class is None:
            return out.value
        return result_class(
            **{
                f: (bool(getattr(out, f)) if kind == "i" else getattr(out, f))
                for f, kind in _native.STRUCTS[out_kind]
            },
        )

    call.__name__ = call.__qualname__ = name + ("_f32" if single else "")
    call.__doc__ = doc + (" Single precision." if single else "")
    call.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    return call


FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _name, _params, _doc in TABLE:
    for _single in (False, True):
        _function = _make(_name, _params, _doc, single=_single)
        FUNCTIONS[_function.__name__] = _function
