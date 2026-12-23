# Copyright (c) 2026 Kevin J. Rice
"""The two functions that fill a caller buffer: hip roof framing and window grid shading."""

from __future__ import annotations

import ctypes
import dataclasses
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check
from ._functions import RafterGroup, WindowGrid, _dataclass

if TYPE_CHECKING:
    from collections.abc import Callable

    from ._functions import FiniteOverhang

_GROUP_LIMIT = 1024
_CELL_LIMIT = 1 << 24
WindowGridShade = _dataclass(
    "WindowGridShade",
    (("cells", "d"), ("total", "d")),
)


def _count(value: object) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value < 2**32:
        message = "grid columns and rows must be integers from 0 to 2**32 - 1"
        raise ValueError(message)
    return value


def _hip_roof_framing(*, single: bool) -> Callable[..., list[Any]]:
    scalar = ctypes.c_float if single else ctypes.c_double
    group_type = _native.result_struct("rafter_group", single=single)
    name = "rm_archgeom_hip_roof_framing" + ("_f32" if single else "")
    function = getattr(_native.LIB, name)
    function.restype = ctypes.c_int32
    function.argtypes = [
        scalar,
        scalar,
        scalar,
        scalar,
        ctypes.POINTER(group_type),
        ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_size_t),
        ctypes.POINTER(_native.Detail),
    ]

    def call(length: float, width: float, pitch: float, spacing: float) -> list[Any]:
        groups = (group_type * _GROUP_LIMIT)()
        written = ctypes.c_size_t()
        detail = _native.Detail()
        code = function(
            float(length),
            float(width),
            float(pitch),
            float(spacing),
            groups,
            _GROUP_LIMIT,
            ctypes.byref(written),
            ctypes.byref(detail),
        )
        if code and detail.field == b"out_len":
            # More than 1024 groups: the spacing is too small (fourth argument).
            detail.field = b"spacing"
            code = (code & 255) | (4 << 8)
        check(code, detail)
        return [RafterGroup(g.kind, g.count, g.length) for g in groups[: written.value]]

    return call


def _window_grid_shade(*, single: bool) -> Callable[..., Any]:
    scalar = ctypes.c_float if single else ctypes.c_double
    suffix = "_f32" if single else ""
    overhang_type = _native.result_struct("finite_overhang", single=single)
    grid_type = _native.result_struct("window_grid", single=single)
    function = getattr(_native.LIB, "rm_archgeom_window_grid_shade" + suffix)
    function.restype = ctypes.c_int32
    function.argtypes = [
        ctypes.POINTER(overhang_type),
        scalar,
        ctypes.POINTER(grid_type),
        scalar,
        scalar,
        ctypes.POINTER(scalar),
        ctypes.c_size_t,
        ctypes.POINTER(scalar),
        ctypes.POINTER(_native.Detail),
    ]

    def call(
        overhang: FiniteOverhang,
        fin_projection: float,
        grid: WindowGrid,
        vertical_angle: float,
        horizontal_angle: float,
    ) -> object:
        native_overhang = overhang_type(*(float(v) for v in dataclasses.astuple(overhang)))
        values = dataclasses.astuple(grid)
        native_grid = grid_type(
            *(float(v) for v in values[:4]),
            _count(values[4]),
            _count(values[5]),
        )
        length = values[4] * values[5]
        if length >= _CELL_LIMIT:
            message = "the grid is too large"
            raise ValueError(message)
        cells = (scalar * length)()
        total = scalar()
        detail = _native.Detail()
        code = function(
            ctypes.byref(native_overhang),
            float(fin_projection),
            ctypes.byref(native_grid),
            float(vertical_angle),
            float(horizontal_angle),
            cells,
            length,
            ctypes.byref(total),
            ctypes.byref(detail),
        )
        check(code, detail)
        return WindowGridShade(tuple(cells), total.value)

    return call


def _named(function: Callable[..., Any], name: str, doc: str) -> Callable[..., Any]:
    function.__name__ = function.__qualname__ = name
    function.__doc__ = doc
    return function


hip_roof_framing = _named(
    _hip_roof_framing(single=False),
    "hip_roof_framing",
    "The rafter groups of a hip roof over a rectangle.",
)
hip_roof_framing_f32 = _named(
    _hip_roof_framing(single=True),
    "hip_roof_framing_f32",
    "The rafter groups of a hip roof over a rectangle. Single precision.",
)
window_grid_shade = _named(
    _window_grid_shade(single=False),
    "window_grid_shade",
    "The shaded areas of a window grid and their sum.",
)
window_grid_shade_f32 = _named(
    _window_grid_shade(single=True),
    "window_grid_shade_f32",
    "The shaded areas of a window grid and their sum. Single precision.",
)
