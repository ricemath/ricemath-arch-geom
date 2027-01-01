# Copyright (c) 2026 Kevin J. Rice
"""Type dispatch over the existing plain, single and C ratio backends."""

from __future__ import annotations

import ctypes
import dataclasses
import functools
import inspect
import sys
from fractions import Fraction
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable


class _Ratio(ctypes.Structure):
    """The C ABI's pair of signed 64-bit integers."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already imported."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked(value: object) -> object:
    """Convert exact inputs once, refusing loss of an integer's bits."""
    if isinstance(value, bool):
        message = "bool is not a real number input"
        raise TypeError(message)
    if isinstance(value, int):
        converted = float(value)
        if converted != value:
            message = "integer cannot be represented exactly by float"
            raise ValueError(message)
        return converted
    return float(value) if isinstance(value, Fraction) else value


def _leaves(value: object) -> list[Any]:
    """Flatten binding records and sequences for type selection, excluding discrete fields."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return [
            x
            for f in dataclasses.fields(value)
            if f.name not in {"columns", "rows"}
            for x in _leaves(getattr(value, f.name))
        ]
    if isinstance(value, (list, tuple)):
        return [x for item in value for x in _leaves(item)]
    return [value]


def _convert(value: object) -> object:
    """Check numeric leaves while preserving the input shape accepted by the binding."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return dataclasses.replace(
            value,
            **{
                f.name: _convert(getattr(value, f.name))
                for f in dataclasses.fields(value)
                if f.name not in {"columns", "rows"}
            },
        )
    if isinstance(value, (list, tuple)):
        return type(value)(_convert(x) for x in value)
    return _checked(value)


def _ratio_call(name: str, values: list[Any], *, exact: bool) -> object:
    """Call the declared C ratio ABI with checked integer and Fraction inputs."""
    pairs = []
    for value in values:
        if isinstance(value, int) and not exact:
            _checked(value)
        fraction = Fraction(value)
        if not (-(2**63) <= fraction.numerator < 2**63 and 0 < fraction.denominator < 2**63):
            message = "ratio numerator or denominator is outside the signed 64-bit C ABI"
            raise OverflowError(message)
        pairs.append(_Ratio(fraction.numerator, fraction.denominator))
    result = _Ratio() if exact else ctypes.c_double()
    function = getattr(_native.LIB, f"rm_archgeom_{name}_ratio")
    function.restype = ctypes.c_int32
    function.argtypes = [
        *([_Ratio] * len(values)),
        ctypes.POINTER(type(result)),
        ctypes.POINTER(_native.Detail),
    ]
    detail = _native.Detail()
    code = function(*pairs, ctypes.byref(result), ctypes.byref(detail))
    check(code, detail)
    if isinstance(result, _Ratio):
        return Fraction(result.num, result.den)
    return result.value


def _wrap(
    name: str,
    plain: Callable[..., Any],
    single: Callable[..., Any],
    real: tuple[str, ...],
    ratio: str,
) -> Callable[..., Any]:
    """Keep one public name and signature while selecting a supported form by type."""
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        # Measurement keywords belong to the existing uncertain dispatcher.
        if "covariance" in kwargs or "correlation" in kwargs:
            return plain(*args, **kwargs)
        bound = signature.bind(*args, **kwargs)
        numeric = {k: v for k, v in bound.arguments.items() if k not in {"kind", "columns", "rows"}}
        leaves = [x for v in numeric.values() for x in _leaves(v)]
        if any(isinstance(x, bool) for x in leaves):
            message = "bool is not a real number input"
            raise TypeError(message)
        if leaves and all(_is_float32(x) for x in leaves):
            return single(*args, **kwargs)
        values = [bound.arguments[p] for p in real if p in bound.arguments]
        if (
            ratio != "-"
            and hasattr(_native.LIB, f"rm_archgeom_{name}_ratio")
            and values
            and all(isinstance(v, (int, Fraction)) for v in values)
        ):
            return _ratio_call(name, values, exact=ratio == "exact")
        if any(isinstance(x, (int, Fraction)) for x in leaves):
            bound.arguments.update({k: _convert(v) for k, v in numeric.items()})
            return plain(*bound.args, **bound.kwargs)
        return plain(*args, **kwargs)

    call.__dict__["__signature__"] = signature
    if hasattr(plain, "__wrapped__"):
        call.__wrapped__ = plain.__wrapped__  # type: ignore[attr-defined]
    else:
        del call.__wrapped__  # type: ignore[attr-defined]
    return call


def _install(namespace: dict[str, Any], forms: dict[str, Any]) -> None:
    """Wrap only existing public bindings; never create suffix exports."""
    for name, (real, ratio, single) in forms.items():
        if name in namespace:
            if single:
                suffix = name + "_f32"
                namespace[suffix] = _wrap(suffix, namespace[suffix], namespace[suffix], real, "-")
            namespace[name] = _wrap(
                name,
                namespace[name],
                namespace[name + "_f32"] if single else namespace[name],
                real,
                ratio,
            )
