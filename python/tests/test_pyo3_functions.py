# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 functions equal the ctypes functions: names, signatures, bits and errors.

Plain pytest (owner rule 0 of 2026-12-07: this project has no pytest-bdd). Each source module
listed in DONE is ported; the other modules come in a continuation row.
"""

from __future__ import annotations

import inspect
import math
import re
import struct
import sys
import threading
import time
from pathlib import Path
from typing import Any

import pyrmatharchgeom as ag
import pytest
from pyrmatharchgeom import _errors

from .test_bdd_pyo3_errors import native, same_error

PACKAGE = Path(__file__).resolve().parents[1] / "pyo3"
STUBS = Path(__file__).resolve().parents[1] / "pyrmatharchgeom" / "__init__.pyi"
# Source module and its public functions (each also has an `_f32` form).
DONE = {"pitch": ("pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length")}
NAMES = tuple(n + s for names in DONE.values() for n in names for s in ("", "_f32"))
# Inputs in range, at the edge, and out of range (each gives a result or a ctypes error).
SAMPLES = {
    "pitch_angle": ((1.0, 2.0), (0.0, 1.0), (7.5, 12.0), (-1.0, 1.0), (1.0, 0.0)),
    "pitch_from_angle": ((0.25,), (0.0,), (1.5,), (-0.5,), (math.nan,)),
    "slope_factor": ((0.5,), (0.0,), (1e3,), (-1.0,), (math.inf,)),
    "rafter_length": (
        (12.0, 0.5),
        (0.0, 0.0),
        (1e308, 1e308),
        (-1.0, 0.5),
        (3.0, math.nan),
    ),
}


def bits(value: float) -> bytes:
    """Return the bytes of a Python float, so that -0.0, 0.0 and NaN payloads compare exactly."""
    return struct.pack("<d", value)


def outcome(function: object, args: tuple[float, ...]) -> tuple[str, object]:
    """Call a function and return its result bits or its error."""
    try:
        return "ok", bits(function(*args))  # type: ignore[operator]
    except (_errors.ArchGeomError, native().ArchGeomError) as error:
        return "error", error


def test_public_names_and_signatures_match() -> None:
    """Each ported name is in both layers with the same parameters, order and defaults."""
    module = native()
    for name in NAMES:
        ours, theirs = getattr(module, name), getattr(ag, name)
        assert inspect.signature(ours) == inspect.signature(theirs), name
        assert callable(ours)
    assert issubclass(module.InvalidInputError, module.ArchGeomError)


def test_results_match_the_ctypes_layer_bit_for_bit() -> None:
    """Results have equal bits, and errors equal class, attributes and message, in f64 and f32."""
    module = native()
    for name in NAMES:
        for args in SAMPLES[name.removesuffix("_f32")]:
            ours = outcome(getattr(module, name), args)
            theirs = outcome(getattr(ag, name), args)
            assert ours[0] == theirs[0], (name, args)
            if ours[0] == "ok":
                assert ours[1] == theirs[1], (name, args)
            else:
                assert isinstance(ours[1], BaseException)
                assert isinstance(theirs[1], BaseException)
                same_error(ours[1], theirs[1])


def test_keywords_work_as_in_the_ctypes_layer() -> None:
    """Keyword calls give the same bits as positional calls."""
    module = native()
    assert bits(module.pitch_angle(run=2.0, rise=1.0)) == bits(
        ag.pitch_angle(run=2.0, rise=1.0)
    )
    assert bits(module.rafter_length_f32(pitch=0.5, run=12.0)) == bits(
        ag.rafter_length_f32(pitch=0.5, run=12.0),
    )


def test_no_unsafe_and_no_numpy_crate() -> None:
    """The pyo3 sources have no `unsafe` keyword and the manifest has no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    manifest = (PACKAGE / "Cargo.toml").read_text(encoding="utf-8")
    assert "numpy" not in manifest
    assert "numpy" not in (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")


def test_gil_is_released_around_pure_math() -> None:
    """A second Python thread counts while the first thread runs only pyo3 calls.

    The long switch interval stops the interpreter from taking the GIL away from a thread, so
    the second thread counts only when a pyo3 call releases the GIL.
    """
    module = native()
    counter = [0]
    done = threading.Event()

    def count() -> None:
        while not done.is_set():
            counter[0] += 1
            time.sleep(0.0001)

    interval = sys.getswitchinterval()
    sys.setswitchinterval(1000)
    worker = threading.Thread(target=count)
    try:
        worker.start()
        before = counter[0]
        deadline = time.monotonic() + 30
        while counter[0] == before and time.monotonic() < deadline:
            module.pitch_angle(1.0, 2.0)
        seen = counter[0] - before
    finally:
        done.set()
        sys.setswitchinterval(interval)
        worker.join(timeout=10)
    assert seen > 0


def test_stubs_match_the_module() -> None:
    """Each ported function has a stub whose parameter names equal the pyo3 signature."""
    module = native()
    for path in (STUBS, STUBS.with_name("_native_pyo3.pyi")):
        text = path.read_text(encoding="utf-8")
        for name in NAMES:
            match = re.search(rf"^def {name}\(([^)]*)\)", text, re.MULTILINE)
            assert match is not None, (path.name, name)
            stub = [
                p.split(":")[0].strip() for p in match.group(1).split(",") if p.strip()
            ]
            assert stub == list(inspect.signature(getattr(module, name)).parameters), (
                name
            )


def test_wrong_argument_types_raise_type_error_in_both_layers() -> None:
    """A string argument is a TypeError or ValueError in both layers."""
    module = native()
    bad: Any = "x"
    with pytest.raises(TypeError):
        module.pitch_angle(bad, 1.0)
    with pytest.raises((TypeError, ValueError)):
        ag.pitch_angle(bad, 1.0)
