# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust bits and check the ctypes package contract."""

from __future__ import annotations

import ast
import ctypes
import dataclasses
import inspect
import math
import os
import re
import struct
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmatharchgeom as ag
import pytest
from pyrmatharchgeom import _functions, _native

if TYPE_CHECKING:
    from collections.abc import Sequence

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyrmatharchgeom"
IDS: dict[int, str] = dict(
    zip(
        (0, 1, 2, 3, 12, 13, 18, 19, 24, 25, 26, 16, 17, 4, 27, 5, 6),
        (row[0] for row in _functions.TABLE),
        strict=True,
    ),
)
RESULTS = Path(
    os.environ.get(
        "RICEMATH_ARCH_GEOM_RESULTS", ROOT / "target/python/fixture_results.tsv"
    ),
)


def require(condition: object) -> None:
    """Fail without a lint exception when a contract is broken."""
    if not condition:
        pytest.fail("package contract mismatch")


def decode(text: str) -> list[float]:
    """Decode the hexadecimal binary64 words emitted by Rust."""
    return (
        []
        if text == "-"
        else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
    )


def cases() -> list[tuple[str, ...]]:
    """Select this row only; later public functions remain out of scope."""
    return [
        tuple(parts[1:])
        for line in RESULTS.read_text(encoding="utf-8").splitlines()
        if (parts := line.split("\t"))[0] == "R" and int(parts[2]) in IDS
    ]


def arguments(name: str, values: list[float]) -> Sequence[object]:
    """Unpack the numbered-call encoding into Python API arguments."""
    if name == "polygon_with_holes_props":
        rings = []
        while values:
            length = int(values[0]) * 2
            rings.append(
                list(
                    zip(
                        values[1 : length + 1 : 2],
                        values[2 : length + 1 : 2],
                        strict=True,
                    )
                ),
            )
            values = values[length + 1 :]
        return [rings[0], rings[1:]]
    if name in {"polygon_props", "polygon_volume_under_plane"}:
        prefix = 3 if name == "polygon_volume_under_plane" else 0
        vertices = list(zip(values[prefix::2], values[prefix + 1 :: 2], strict=True))
        return [vertices, *values[:prefix]]
    return values


@pytest.mark.parametrize("row", cases())
def test_function_matches_core(row: tuple[str, ...]) -> None:
    """Given native Rust outputs, every binding returns identical bits or error attribution."""
    precision, identifier, _, encoded, expected, status, field = row
    name = IDS[int(identifier)]
    function = getattr(ag, name + ("_f32" if precision == "f32" else ""))
    args = arguments(name, decode(encoded))
    if int(status):
        with pytest.raises(ag.ArchGeomError) as caught:
            function(*args)
        # Numbered calls pack all holes in one argument; C exposes pointers and counts.
        expected_status = int(status)
        if name == "polygon_with_holes_props" and field == "holes":
            expected_status += 256
        require(caught.value.status == expected_status)
        require(caught.value.name == ("" if field == "-" else field))
        return
    result = function(*args)
    values = (
        dataclasses.astuple(result)
        if dataclasses.is_dataclass(result) and not isinstance(result, type)
        else (result,)
    )
    # Hex words come from one run of the Rust core, never from the binding under test.
    # Rust widens f32 results to f64; pack back to f32 before comparing their bits.
    fmt = "<f" if precision == "f32" else "<d"
    expected_values = decode(expected)
    if name == "ramp_check":
        expected_values.append(float(all(expected_values)))
    require(
        [struct.pack(fmt, v) for v in values]
        == [struct.pack(fmt, v) for v in expected_values]
    )
    if name == "ramp_check":
        require(all(isinstance(v, bool) for v in values))


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("pitch_angle", (1.0, 0.0)),
        ("arc_from_chord_rise", (0.0, 1.0)),
        ("polygon_props", ([(0.0, 0.0)],)),
        ("resultant_slope", (math.nan, 1.0)),
        ("hip_valley", (-1.0, 0.5, 0.5)),
    ],
)
def test_error_carries_c_code_and_detail(
    name: str, args: tuple[object, ...], suffix: str
) -> None:
    """Given invalid input, the exception preserves the detail of the matching C call."""
    single = bool(suffix)
    scalar = ctypes.c_float if single else ctypes.c_double
    out_kind = next(row[2] for row in _native.PROTOTYPES if row[0] == name)
    out_type = (
        scalar
        if out_kind == "scalar"
        else _native.result_struct(out_kind, single=single)
    )
    out, detail = out_type(), _native.Detail()
    c_args = list(args)
    if name == "polygon_props":
        c_args = [(scalar * 2)(0.0, 0.0), 1]
    status = getattr(_native.LIB, "rm_archgeom_" + name + suffix)(
        *c_args,
        ctypes.byref(out),
        ctypes.byref(detail),
    )
    with pytest.raises(ag.InvalidInputError) as caught:
        getattr(ag, name + suffix)(*args)
    raised = caught.value
    require(isinstance(raised, ValueError))
    require(
        (raised.status, raised.name, raised.reason, raised.position)
        == (
            status,
            detail.field.decode(),
            detail.reason.decode(),
            (status >> 8) - 1,
        ),
    )


def test_not_finite_is_arithmetic_error() -> None:
    """Given overflow, a numeric exception has no argument position."""
    with pytest.raises(ag.NotFiniteError) as caught:
        ag.rafter_length(sys.float_info.max, 2.0)
    require(isinstance(caught.value, ArithmeticError))
    require(caught.value.position is None)
    require(caught.value.status == ag.NotFiniteError.kind_value)


def test_all_names_are_in_the_stub() -> None:
    """Given exports, the stub declares each name with matching parameter names."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    declared = {
        n.name for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
    }
    for name in ag.__all__:
        require(name in declared)
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            require(
                list(inspect.signature(getattr(ag, node.name)).parameters)
                == [a.arg for a in node.args.args],
            )


def test_version_is_the_crate_version() -> None:
    """Given the C version function, the package version equals Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    require(match and match[1] == ag.__version__)


def test_missing_library_fails_the_import() -> None:
    """Given an explicit missing library, a fresh interpreter import fails."""
    env = os.environ | {"RICEMATH_ARCH_GEOM_LIB": str(ROOT / "target/no-such-lib.so")}
    code = (
        "try:\n import pyrmatharchgeom\n"
        "except OSError as e:\n assert type(e).__name__ == 'LibraryNotFoundError'\n"
        "else:\n raise RuntimeError('import succeeded')"
    )
    pid = os.posix_spawn(sys.executable, [sys.executable, "-c", code], env)
    _, status = os.waitpid(pid, 0)
    require(status == 0)
