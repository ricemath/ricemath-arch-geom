# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs for the existing function names, over the C `_propagate` exports.

A measured value is any object with numeric `nominal` and `std_dev` attributes. The plain call
runs first and unchanged; only after it fails with a TypeError are the arguments inspected for
these attributes. Each result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with the
operators of the caller's objects, so the caller's library keeps the correlation of results.
"""

from __future__ import annotations

import ctypes
import dataclasses
import functools
import inspect
import math
import warnings
from typing import TYPE_CHECKING, Any, Protocol, SupportsFloat, cast

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable

_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2
_UNAVAILABLE_STATUS = 8
_BYTE = 256
_REASON_LIMIT = 127

_HIP = ("plan_length", "length", "pitch", "plan_angle", "dihedral")
_ARC = ("radius", "angle", "chord", "rise", "arc_length", "area")
# Names of the outputs of each in-scope function, in the order of the C export. A plain result
# struct has the same names in the same order; a scalar result has one name.
_OUTPUTS: dict[str, tuple[str, ...]] = {
    "pitch_angle": ("angle",),
    "pitch_from_angle": ("pitch",),
    "slope_factor": ("slope_factor",),
    "rafter_length": ("length",),
    "hip_valley": _HIP,
    "hip_valley_at_corner": _HIP,
    "roof_surface_area": ("area",),
    "gable_end_area": ("area",),
    "prismoidal_volume": ("volume",),
    "average_end_area_volume": ("volume",),
    "frustum_volume": ("volume",),
    "cone_frustum_volume": ("volume",),
    "spherical_cap_volume": ("volume",),
    "arc_from_chord_rise": _ARC,
    "arc_from_radius_angle": _ARC,
    "stair_layout": (
        "risers",
        "riser",
        "treads",
        "total_run",
        "angle",
        "nosing_line",
        "step_sum",
    ),
    "spiral_stair_layout": (
        "risers",
        "riser",
        "treads",
        "tread_angle",
        "walkline_tread",
        "walkline_angle",
        "rise_per_turn",
    ),
    "ramp_layout": (
        "runs",
        "run_rise",
        "run_length",
        "slope_length",
        "total_length",
        "angle",
    ),
    "curved_ramp_slopes": ("inner", "centre", "outer", "centre_length"),
    "resultant_slope": ("slope",),
    "shadow_angles": ("horizontal", "vertical", "facing"),
    "overhang_shade": ("fraction",),
    "overhang_projection": ("projection",),
    "fin_shade": ("fraction",),
    "finite_overhang_shade": ("fraction",),
    "overhang_fins_shade": ("fraction",),
    "rafter_cuts": ("backing_a", "backing_b", "side_cut_a", "side_cut_b"),
    "winder_tread": ("narrow_width", "walkline_width", "wide_width", "area"),
    "flight_clear_height": ("vertical", "normal"),
    "winder_clear_height": ("clear_height",),
    "headroom_opening_start": ("opening_start",),
    "stair_landings": ("risers", "flights", "riser", "landing_height", "total_run"),
}
_COUNT_FIELDS = {"risers", "treads", "runs", "flights", "landings"}
_FLAG_FIELDS = {"facing"}
IN_SCOPE = frozenset(_OUTPUTS)


class NearLimitWarning(UserWarning):
    """An input, or its two-standard-deviation interval, is near a limit or a formula seam."""


def is_measured(value: object) -> bool:
    """Return True when the object has `nominal` and `std_dev` attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _fields(value: object) -> list[Any]:
    return [getattr(value, f.name) for f in dataclasses.fields(value)]  # type: ignore[arg-type]


def _is_record(value: object) -> bool:
    return dataclasses.is_dataclass(value) and not isinstance(value, type)


def _flatten(params: tuple[str, ...], bound: dict[str, Any]) -> list[tuple[str, Any]]:
    flat: list[tuple[str, Any]] = []
    for name in params:
        value = bound[name]
        if _is_record(value):
            flat += [
                (f"{name}.{f.name}", getattr(value, f.name))
                for f in dataclasses.fields(value)
            ]
        else:
            flat.append((name, value))
    return flat


class _Measured(Protocol):
    nominal: float
    std_dev: float


def _read(name: str, value: object) -> tuple[float, float, bool]:
    """Return (nominal, std_dev, measured) of one argument; the checks of a plain float apply."""
    if not is_measured(value):
        return float(cast("SupportsFloat", value)), 0.0, False
    measured = cast("_Measured", value)
    nominal = float(measured.nominal)
    std_dev = float(measured.std_dev)
    if not math.isfinite(std_dev) or std_dev < 0.0:
        message = f"std_dev of {name} must be finite and >= 0, found {std_dev!r}"
        raise ValueError(message)
    return nominal, std_dev, True


def _correlation(
    values: list[Any], sds: list[float], measured: list[bool]
) -> list[float] | None:
    count = len(values)
    matrix = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    used = False
    for i in range(count):
        for j in range(i + 1, count):
            if not (measured[i] and measured[j]) or sds[i] == 0.0 or sds[j] == 0.0:
                continue
            if values[i] is values[j]:
                rho = 1.0
            else:
                covariance = getattr(values[i], "covariance", None)
                rho = (
                    float(covariance(values[j])) / (sds[i] * sds[j])
                    if covariance
                    else 0.0
                )
            if rho != 0.0:
                matrix[i][j] = matrix[j][i] = rho
                used = True
    return [x for row in matrix for x in row] if used else None


def _note_text(note: int) -> str:
    function = _native.LIB.rm_arch_geom_note_text
    function.restype, function.argtypes = ctypes.c_char_p, [ctypes.c_int32]
    text = function(note)
    return text.decode() if text else f"note {note}"


def _warn_notes(names: list[str], notes: list[int]) -> None:
    seen: set[int] = set()
    for note in notes:
        if note % _BYTE != _NOTE_NEAR_LIMIT or note in seen:
            continue
        seen.add(note)
        position = note // _BYTE - 1
        if 0 <= position < len(names):
            text = (
                f"input {names[position]} is within two standard deviations of a limit"
            )
        else:
            text = "an input is within two standard deviations of a formula seam"
        warnings.warn(text, NearLimitWarning, stacklevel=4)


def _structs(scalar: type) -> tuple[Any, Any]:
    measured = type(
        "Measured", (ctypes.Structure,), {"_fields_": [("v", scalar), ("s", scalar)]}
    )
    out = type(
        "MeasuredOut",
        (ctypes.Structure,),
        {"_fields_": [("v", scalar), ("s", scalar), ("note", ctypes.c_int32)]},
    )
    return measured, out


def _call_c(
    name: str,
    reads: list[tuple[float, float, bool]],
    corr: list[float] | None,
    *,
    single: bool,
) -> tuple[list[Any], Any]:
    scalar = ctypes.c_float if single else ctypes.c_double
    measured_type, out_type = _structs(scalar)
    count, n_out = len(reads), len(_OUTPUTS[name])
    function = getattr(
        _native.LIB, f"rm_arch_geom_{name}_propagate" + ("_f32" if single else "")
    )
    function.restype = ctypes.c_int32
    function.argtypes = [
        ctypes.c_void_p,
        ctypes.c_void_p,
        ctypes.c_void_p,
        ctypes.c_void_p,
        ctypes.POINTER(_native.Detail),
    ]
    inputs = (measured_type * count)(
        *[measured_type(nominal, sd) for nominal, sd, _ in reads]
    )
    matrix = None if corr is None else (scalar * len(corr))(*corr)
    outs = (out_type * n_out)()
    gradient = (scalar * (n_out * count))()
    detail = _native.Detail()
    code = function(
        ctypes.addressof(inputs),
        None if matrix is None else ctypes.addressof(matrix),
        ctypes.addressof(outs),
        ctypes.addressof(gradient),
        ctypes.byref(detail),
    )
    check(code, detail)
    return list(outs), list(gradient)


def _propagate(
    name: str,
    plain: Callable[..., Any],
    *,
    single: bool,
    cls: type | None,
    call: tuple[tuple[Any, ...], dict[str, Any]],
) -> object:
    args, kwargs = call
    signature = inspect.signature(plain)
    bound = signature.bind(*args, **kwargs).arguments
    flat = _flatten(tuple(signature.parameters), bound)
    reads = [_read(label, value) for label, value in flat]
    names = [label for label, _ in flat]
    values = [value for _, value in flat]
    measured = [m for _, _, m in reads]
    corr = _correlation(values, [s for _, s, _ in reads], measured)
    outs, gradient = _call_c(name, reads, corr, single=single)
    fields = _OUTPUTS[name]
    count = len(reads)
    notes = [o.note for o in outs]
    _warn_notes(names, notes)
    available = [n % _BYTE != _NOTE_UNAVAILABLE for n in notes]
    if (not available[0] and len(fields) == 1) or not any(available):
        detail = _native.Detail(
            field=fields[0].encode(),
            reason=_note_text(notes[0]).encode()[:_REASON_LIMIT],
        )
        check(_UNAVAILABLE_STATUS, detail)
    result: dict[str, Any] = {}
    unavailable: dict[str, str] = {}
    for k, field in enumerate(fields):
        if not available[k]:
            result[field] = None
            unavailable[field] = _note_text(notes[k])
        elif field in _COUNT_FIELDS:
            result[field] = int(outs[k].v)
        elif field in _FLAG_FIELDS:
            result[field] = bool(outs[k].v)
        else:
            terms = [
                gradient[k * count + i] * (values[i] - values[i].nominal)
                for i in range(count)
                if measured[i]
            ]
            result[field] = (
                outs[k].v + functools.reduce(lambda a, b: a + b, terms)
                if terms
                else outs[k].v
            )
    if cls is None:
        return result[fields[0]]
    built = cls(**result)
    object.__setattr__(built, "unavailable", unavailable)
    return built


def wrap(
    name: str, plain: Callable[..., Any], *, single: bool, cls: type | None
) -> Callable[..., object]:
    """Return `plain` with the uncertain path added after a failed plain number check."""

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError:
            if not any(
                is_measured(a)
                or (_is_record(a) and any(is_measured(f) for f in _fields(a)))
                for a in (*args, *kwargs.values())
            ):
                raise
        return _propagate(name, plain, single=single, cls=cls, call=(args, kwargs))

    call.__signature__ = inspect.signature(plain)  # type: ignore[attr-defined]
    if hasattr(plain, "__wrapped__"):
        call.__wrapped__ = plain.__wrapped__  # type: ignore[attr-defined]
    else:
        del call.__wrapped__  # type: ignore[attr-defined]
    return call
