# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust results for shade, stair, and volume bindings."""

from __future__ import annotations

import ctypes
import dataclasses
import os
import struct
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
import ricemath_arch_geom as ag
from ricemath_arch_geom import _native

if TYPE_CHECKING:
    from collections.abc import Sequence

MIN_INPUTS = 2
NAMES = dict(
    zip(
        (20, 21, 22, 23, 28, 14, 15, 29, 7, 8, 9, 10, 11, 30, 31),
        (
            "shadow_angles",
            "overhang_shade",
            "overhang_projection",
            "fin_shade",
            "finite_overhang_shade",
            "stair_layout",
            "stair_check",
            "spiral_stair_layout",
            "prismoidal_volume",
            "average_end_area_volume",
            "frustum_volume",
            "cone_frustum_volume",
            "spherical_cap_volume",
            "grid_volume",
            "truncated_prism_volume",
        ),
        strict=True,
    ),
)
RESULTS = Path(
    os.environ.get(
        "RICEMATH_ARCH_GEOM_RESULTS",
        Path(__file__).resolve().parents[2] / "target/python/fixture_results.tsv",
    ),
)


def require(condition: object) -> None:
    """Fail when a binding contract differs from native behavior."""
    if not condition:
        pytest.fail("binding contract mismatch")


def decode(text: str) -> list[float]:
    """Decode hexadecimal f64 words emitted by the Rust core runner."""
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


def arguments(name: str, values: list[float]) -> Sequence[object]:
    """Unpack native numbered-call inputs into public Python arguments."""
    if name == "finite_overhang_shade":
        return [ag.FiniteOverhang(*values[:4]), *values[4:]]
    if name == "stair_check":
        return [*values[:2], ag.StairLimits(*values[2:])]
    if name == "grid_volume":
        return [values[4:], int(values[0]), *values[1:4]]
    if name == "truncated_prism_volume":
        return [list(zip(values[:6:2], values[1:6:2], strict=True)), values[6:]]
    return values


ROWS = [
    tuple(p[1:])
    for line in RESULTS.read_text(encoding="utf-8").splitlines()
    if (p := line.split("\t"))[0] == "R" and int(p[2]) in NAMES and p[6] == "0"
]


@pytest.mark.parametrize("row", ROWS)
def test_function_matches_core(row: tuple[str, ...]) -> None:
    """Given Rust hex words, when either precision runs, then every result bit matches."""
    precision, identifier, _, encoded, expected, _, _ = row
    name = NAMES[int(identifier)]
    result = getattr(ag, name + ("_f32" if precision == "f32" else ""))(
        *arguments(name, decode(encoded)),
    )
    values = dataclasses.astuple(result) if dataclasses.is_dataclass(result) else (result,)
    wanted = decode(expected)
    if name == "stair_check":
        wanted.append(float(all(wanted)))
    # Hex words come from one run of the Rust core, never the binding under test.
    # The runner widens f32 to f64; struct.pack("<f", v) restores the f32 bits.
    fmt = "<f" if precision == "f32" else "<d"
    require([struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in wanted])


def test_each_function_has_two_inputs_per_precision() -> None:
    """Given native cases, then every function has at least two valid inputs per precision."""
    for identifier in NAMES:
        for precision in ("f32", "f64"):
            require(
                len({r[3] for r in ROWS if r[0] == precision and int(r[1]) == identifier})
                >= MIN_INPUTS,
            )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("overhang_shade", (-1.0, 0.0, 1.0, 0.5)),
        ("spiral_stair_layout", (1.0, 0.0, 1.0, 1.0)),
        ("spherical_cap_volume", (-1.0, 1.0)),
    ],
)
def test_error_matches_c_detail(name: str, args: tuple[float, ...], suffix: str) -> None:
    """Given invalid input, when called, then exception status and detail match C."""
    function = getattr(_native.LIB, "rm_archgeom_" + name + suffix)
    out = function.argtypes[-2]._type_()
    detail = _native.Detail()
    status = function(*args, ctypes.byref(out), ctypes.byref(detail))
    with pytest.raises(ag.InvalidInputError) as caught:
        getattr(ag, name + suffix)(*args)
    error = caught.value
    require(
        (error.status, error.name, error.reason, error.position)
        == (
            status,
            detail.field.decode(),
            detail.reason.decode(),
            (status >> 8) - 1,
        ),
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("vertices", "heights"),
    [([], [1, 2, 3]), ([(0, 0), (1, 0), (0, 1)], []), ([(0, 0), (1, 0)], [1, 2, 3])],
)
def test_triangle_buffers_are_checked(
    vertices: list[tuple[int, int]],
    heights: list[int],
    suffix: str,
) -> None:
    """Given short triangle buffers, when called, then reject before reading C memory."""
    with pytest.raises(ValueError, match="must contain three"):
        getattr(ag, "truncated_prism_volume" + suffix)(vertices, heights)
