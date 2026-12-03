"""Package tests for part 1: functions, errors, stubs, version and loader."""

from __future__ import annotations

import ast
import dataclasses
import inspect
import math
import os
import re
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest

import ricemath_arch_geom as ag

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "ricemath_arch_geom"
SQUARE = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
BIG = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]
HOLE = [(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]
HALF_ANGLE = 2 * math.asin(0.8)
SQRT_2 = math.sqrt(2.0)

# Expected values come from the formulas of the core written in Python, with
# exactly representable inputs; the cases whose result is exact in binary compare
# equal at once. Other results compare within 1e-12 (f32: 1e-5), because the bits of
# one run of the Rust core were not available when the file was written.
CASES: list[tuple[str, tuple[Any, ...], Any]] = [
    ("slope_factor", (0.75,), 1.25),
    ("slope_factor", (0.0,), 1.0),
    ("rafter_length", (4.0, 0.75), 5.0),
    ("rafter_length", (8.0, 0.75), 10.0),
    ("pitch_angle", (1.0, 1.0), math.pi / 4),
    ("pitch_angle", (0.0, 2.0), 0.0),
    ("pitch_from_angle", (math.pi / 4,), 1.0),
    ("pitch_from_angle", (0.0,), 0.0),
    ("roof_surface_area", (100.0, 0.75), 125.0),
    ("roof_surface_area", (8.0, 0.0), 8.0),
    ("gable_end_area", (8.0, 0.75), 12.0),
    ("gable_end_area", (4.0, 0.5), 2.0),
    ("resultant_slope", (3.0, 4.0), 5.0),
    ("resultant_slope", (-5.0, 12.0), 13.0),
    ("polygon_volume_under_plane", (SQUARE, 2.0, 0.0, 0.0), 2.0),
    ("polygon_volume_under_plane", (SQUARE, 2.0, 1.0, 0.0), 2.5),
    ("polygon_props", (SQUARE,), {"area": 1.0, "perimeter": 4.0, "cx": 0.5, "cy": 0.5}),
    ("polygon_props", (BIG,), {"area": 16.0, "signed_area": 16.0, "cx": 2.0, "cy": 2.0}),
    ("polygon_with_holes_props", (BIG, [HOLE]), {"area": 15.0, "perimeter": 20.0}),
    ("polygon_with_holes_props", (BIG, []), {"area": 16.0, "perimeter": 16.0}),
    (
        "curved_ramp_slopes",
        (2.0, 1.0, 3.0, 2.0),
        {"inner": 1.0, "centre": 2 / 3, "outer": 0.5, "centre_length": math.sqrt(13.0)},
    ),
    ("curved_ramp_slopes", (1.0, 1.0, 2.0, 2.0), {"inner": 1.0, "outer": 1 / 3}),
    (
        "ramp_layout",
        (3.0, 0.75, 3.0, 0.0),
        {"runs": 1, "run_rise": 3.0, "run_length": 4.0, "total_length": 4.0},
    ),
    ("ramp_layout", (6.0, 0.75, 3.0, 0.0), {"runs": 2, "run_rise": 3.0}),
    (
        "ramp_check",
        (1.0, 12.0, 0.1, 0.75),
        {"slope_ok": True, "rise_ok": False, "all_ok": False},
    ),
    ("ramp_check", (0.5, 12.0, 0.1, 0.75), {"slope_ok": True, "rise_ok": True, "all_ok": True}),
    (
        "hip_valley",
        (2.0, 0.5, 0.5),
        {
            "plan_length": 4 * SQRT_2,
            "length": math.sqrt(34.0),
            "pitch": 2 / (4 * SQRT_2),
            "plan_angle": math.pi / 4,
        },
    ),
    ("hip_valley", (3.0, 1.0, 1.0), {"plan_length": 3 * SQRT_2, "plan_angle": math.pi / 4}),
    ("hip_valley_at_corner", (2.0, 0.5, 0.5, 1.0), {"plan_angle": 0.5}),
    ("hip_valley_at_corner", (2.0, 0.5, 0.5, math.pi / 2), {"plan_angle": math.pi / 4}),
    (
        "arc_from_radius_angle",
        (5.0, HALF_ANGLE),
        {"radius": 5.0, "chord": 8.0, "rise": 2.0, "arc_length": 5 * HALF_ANGLE},
    ),
    ("arc_from_chord_rise", (8.0, 2.0), {"radius": 5.0, "chord": 8.0, "angle": HALF_ANGLE}),
    ("arc_from_chord_rise", (6.0, 3.0), {"radius": 3.0, "chord": 6.0, "angle": math.pi}),
]
# One error case per module: function, arguments, class, name, C parameter position.
ERRORS = [
    ("pitch_angle", (1.0, 0.0), ag.InvalidInputError, "run", 1),
    ("arc_from_chord_rise", (0.0, 1.0), ag.InvalidInputError, "chord", 0),
    ("polygon_props", ([(0.0, 0.0), (1.0, 0.0)],), ag.InvalidInputError, "vertices", 0),
    ("polygon_with_holes_props", ([(0.0, 0.0)], []), ag.InvalidInputError, "outer", 0),
    ("resultant_slope", (math.nan, 1.0), ag.InvalidInputError, "running", 0),
    ("curved_ramp_slopes", (1.0, 1.0, 1.0, 2.0), ag.InvalidInputError, "width", 3),
    ("hip_valley", (-1.0, 0.5, 0.5), ag.InvalidInputError, "rise", 0),
    ("gable_end_area", (4.0, -1.0), ag.InvalidInputError, "pitch", 1),
]


def single(value: float) -> float:
    """Round a number to binary32."""
    return struct.unpack("<f", struct.pack("<f", value))[0]


def same(actual: Any, expected: Any, *, narrow: bool) -> bool:
    """Compare equal at once, else within the tolerance of the precision."""
    if isinstance(expected, bool):
        return actual is expected
    if narrow:
        expected = single(expected)
    tolerance = 1e-5 if narrow else 1e-12
    return actual == expected or math.isclose(
        actual,
        expected,
        rel_tol=tolerance,
        abs_tol=tolerance,
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "args", "expected"), CASES)
def test_function_matches_core(name: str, args: tuple[Any, ...], expected: Any, suffix: str) -> None:
    """Given valid inputs, a function and its f32 twin return the core values."""
    result = getattr(ag, name + suffix)(*args)
    narrow = bool(suffix)
    if isinstance(expected, dict):
        assert dataclasses.is_dataclass(result)
        for field, value in expected.items():
            assert same(getattr(result, field), value, narrow=narrow), field
    else:
        assert same(result, expected, narrow=narrow)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "args", "error", "field", "position"), ERRORS)
def test_error_carries_c_code_and_detail(
    name: str,
    args: tuple[Any, ...],
    error: type[ag.ArchGeomError],
    field: str,
    position: int,
    suffix: str,
) -> None:
    """Given an error input, a function raises the class with the C code and detail."""
    with pytest.raises(error) as caught:
        getattr(ag, name + suffix)(*args)
    raised = caught.value
    assert isinstance(raised, ValueError)
    assert raised.status == 1 + 256 * (position + 1)
    assert raised.kind == 1
    assert raised.kind_name
    assert raised.name == field
    assert raised.reason
    assert raised.position == position


def test_not_finite_is_arithmetic_error() -> None:
    """Given a result that overflows, the error is an ArithmeticError with no position."""
    with pytest.raises(ag.NotFiniteError) as caught:
        ag.resultant_slope(1e308, 1e308)
    assert isinstance(caught.value, ArithmeticError)
    assert caught.value.position is None
    assert caught.value.status == 2


def stub_signatures() -> dict[str, list[str]]:
    """Read the parameter names of every function of the stub file."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_all_names_are_in_the_stub() -> None:
    """Given `__all__`, every name is in `__init__.pyi` with the same parameters."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    declared = {n.name for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    functions = stub_signatures()
    for name in ag.__all__:
        assert name in declared, name
        if name in functions:
            assert list(inspect.signature(getattr(ag, name)).parameters) == functions[name]


def test_version_is_the_crate_version() -> None:
    """Given the C version function, `__version__` equals the version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    assert match
    assert match[1] == ag.__version__


def test_missing_library_fails_the_import() -> None:
    """Given a missing library file, the import fails with LibraryNotFoundError."""
    env = {**os.environ, "RICEMATH_ARCH_GEOM_LIB": str(ROOT / "target" / "no-such-lib.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    code = "import ricemath_arch_geom"
    done = subprocess.run(
        [sys.executable, "-c", code],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
