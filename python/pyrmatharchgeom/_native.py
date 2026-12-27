# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and declare its prototypes with ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ENV = "RICEMATH_ARCH_GEOM_LIB"
ROOT = Path(__file__).resolve().parents[2]


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that `load` searches."""


class Detail(ctypes.Structure):
    """Mirror of `rm_archgeom_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _floats(*names: str) -> tuple[tuple[str, str], ...]:
    return tuple((name, "d") for name in names)


# Result structs: fields with kinds (d: the precision, u: uint32, i: int32 flag).
STRUCTS: dict[str, tuple[tuple[str, str], ...]] = {
    "hip_valley_result": _floats("plan_length", "length", "pitch", "plan_angle", "dihedral"),
    "arc_segment": _floats("radius", "angle", "chord", "rise", "arc_length", "area"),
    "polygon_props_result": _floats("area", "signed_area", "perimeter", "cx", "cy"),
    "curved_ramp_slopes_result": _floats("inner", "centre", "outer", "centre_length"),
    "ramp_layout_result": (
        ("runs", "u"),
        *_floats("run_rise", "run_length", "slope_length", "total_length", "angle"),
    ),
    "ramp_check_result": tuple((f, "i") for f in ("slope_ok", "rise_ok", "all_ok")),
}
_KINDS = {"u": ctypes.c_uint32, "i": ctypes.c_int32}


def _struct(name: str, *, single: bool) -> type[ctypes.Structure]:
    scalar = ctypes.c_float if single else ctypes.c_double
    fields = tuple((f, _KINDS.get(k, scalar)) for f, k in STRUCTS[name])
    return type(name, (ctypes.Structure,), {"_fields_": fields})


_CLASSES = {(n, s): _struct(n, single=s) for n in STRUCTS for s in (False, True)}


def result_struct(name: str, *, single: bool) -> type[ctypes.Structure]:
    """Return the ctypes class of a result struct in one precision."""
    return _CLASSES[name, single]


# Every C function in the export order of capi/src/lib.rs: name, C argument kinds,
# output kind. Kinds: val (precision), arr, len, rings, lens. The output is "scalar" or
# a struct name; the output and `detail` come last. Functions of other rows have no
# result struct declared here and are not exported by the package.
_V, _OUT = "val", "scalar"
PROTOTYPES: tuple[tuple[str, tuple[str, ...], str], ...] = (
    ("pitch_angle", (_V, _V), _OUT),
    ("pitch_from_angle", (_V,), _OUT),
    ("slope_factor", (_V,), _OUT),
    ("rafter_length", (_V, _V), _OUT),
    ("hip_valley", (_V, _V, _V), "hip_valley_result"),
    ("roof_surface_area", (_V, _V), _OUT),
    ("gable_end_area", (_V, _V), _OUT),
    ("arc_from_chord_rise", (_V, _V), "arc_segment"),
    ("arc_from_radius_angle", (_V, _V), "arc_segment"),
    ("ramp_layout", (_V,) * 4, "ramp_layout_result"),
    ("ramp_check", (_V,) * 4, "ramp_check_result"),
    ("polygon_props", ("arr", "len"), "polygon_props_result"),
    ("polygon_volume_under_plane", ("arr", "len", _V, _V, _V), _OUT),
    ("polygon_with_holes_props", ("arr", "len", "rings", "lens", "len"), "polygon_props_result"),
    ("curved_ramp_slopes", (_V,) * 4, "curved_ramp_slopes_result"),
    ("resultant_slope", (_V, _V), _OUT),
    ("hip_valley_at_corner", (_V,) * 4, "hip_valley_result"),
)
# Functions with no precision twin and no detail argument.
FIXED = {
    "rm_archgeom_error_kind": (ctypes.c_int32, (ctypes.c_int32,)),
    "rm_archgeom_error_kind_name": (ctypes.c_char_p, (ctypes.c_int32,)),
    "rm_archgeom_version": (ctypes.c_char_p, ()),
}


def _library_name() -> str:
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    prefix = "" if sys.platform == "win32" else "lib"
    return f"{prefix}ricemath_arch_geom_capi{suffix}"


def _bundled_path() -> Path:
    """Return the library path inside an installed wheel."""
    return Path(__file__).resolve().parent / "_lib" / _library_name()


def _default_path() -> Path:
    return ROOT / "target" / "release" / _library_name()


def _module_path() -> Path | None:
    """Return the file of the pyo3 module, found without an import; it holds the C functions."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ctypes.CDLL:
    """Load the C library from `RICEMATH_ARCH_GEOM_LIB`, else `_lib/`, else `target/release`.

    The last place is the file of the pyo3 module: a source package links the C functions into it.
    """
    given = os.environ.get(ENV)
    module = _module_path()
    places = [Path(given)] if given else [_bundled_path(), _default_path()]
    if not given and module is not None:
        places.append(module)
    for path in places:
        if path.is_file():
            return ctypes.CDLL(str(path))
    message = (
        f"C library not found: set {ENV} (a path), install a wheel with {_bundled_path()},"
        f" build {_default_path()} or use the pyo3 module file ({module})"
    )
    raise LibraryNotFoundError(message)


def _argtypes(kinds: tuple[str, ...], out: str, *, single: bool) -> list[object]:
    scalar = ctypes.c_float if single else ctypes.c_double
    table = {
        "val": scalar,
        "arr": ctypes.POINTER(scalar),
        "len": ctypes.c_size_t,
        "int": ctypes.c_int32,
        "rings": ctypes.POINTER(ctypes.POINTER(scalar)),
        "lens": ctypes.POINTER(ctypes.c_size_t),
    }
    result = ctypes.POINTER(scalar if out == "scalar" else result_struct(out, single=single))
    return [*(table[k] for k in kinds), result, ctypes.POINTER(Detail)]


def _declare(lib: ctypes.CDLL) -> None:
    for name, (restype, argtypes) in FIXED.items():
        function = getattr(lib, name)
        function.restype, function.argtypes = restype, list(argtypes)
    for name, kinds, out in PROTOTYPES:
        for single in (False, True):
            function = getattr(lib, f"rm_archgeom_{name}" + ("_f32" if single else ""))
            function.restype = ctypes.c_int32
            function.argtypes = _argtypes(kinds, out, single=single)


LIB = load()
_declare(LIB)
