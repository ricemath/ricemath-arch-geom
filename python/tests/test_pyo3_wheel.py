# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel: pyo3 module in use, ctypes fallback, wheel contents, workflow and docs.

Plain pytest (owner rule 0 of 2026-12-07: this project has no pytest-bdd). The tests that need the
installed wheel run in the wheel step of tools/gate.sh, which sets `RICEMATH_ARCH_GEOM_WHEEL` to the
built wheel; elsewhere they are skipped.
"""

from __future__ import annotations

import inspect
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmarchgeom as ag
import pytest
from pyrmarchgeom import _errors

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("RICEMATH_ARCH_GEOM_WHEEL")
PYO3_NAMES = ("pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length")
installed = pytest.mark.skipif(not WHEEL, reason="RICEMATH_ARCH_GEOM_WHEEL is not set")


@installed
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then `_native_pyo3` is the compiled module."""
    module = ag.NATIVE_PYO3
    assert module is not None
    assert module.__name__ == "pyrmarchgeom._native_pyo3"
    assert Path(module.__file__ or "").suffix in {".so", ".pyd"}
    assert Path(ag.__file__).parent == Path(module.__file__ or "").parent
    for name in PYO3_NAMES:
        for full in (name, name + "_f32"):
            assert getattr(ag, full).__wrapped__ is getattr(module, full), full


@installed
def test_installed_wheel_maps_pyo3_errors_to_the_public_classes() -> None:
    """Given the pyo3 module in use, when a call fails, then the error is a public class."""
    with pytest.raises(_errors.InvalidInputError) as info:
        ag.slope_factor(-1.0)
    assert isinstance(info.value, ag.ArchGeomError)
    assert info.value.status != 0


@installed
def test_wheel_contents() -> None:
    """Given the built wheel, when listed, then it holds the pyo3 module and the ctypes layer."""
    names = zipfile.ZipFile(WHEEL or "").namelist()
    assert any(re.fullmatch(r"pyrmarchgeom/_native_pyo3\.(abi3\.so|pyd)", n) for n in names)
    for part in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        assert "pyrmarchgeom/" + part in names, part
    assert any(n.startswith("pyrmarchgeom/_lib/") for n in names)
    assert "-abi3-" in Path(WHEEL or "").name


def test_fallback_to_the_ctypes_layer() -> None:
    """Given `_native_pyo3` cannot be imported, when imported, then ctypes serves the same names."""
    script = (
        "import sys; sys.modules['pyrmarchgeom._native_pyo3'] = None\n"
        "import inspect, pyrmarchgeom as ag\n"
        "assert ag.NATIVE_PYO3 is None\n"
        "assert not hasattr(ag.pitch_angle, '__wrapped__')\n"
        "print(sorted(ag.__all__))\n"
        "print([str(inspect.signature(getattr(ag, n))) for n in sorted(ag.__all__)"
        " if inspect.isfunction(getattr(ag, n))])\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", script], capture_output=True, text=True, check=True, timeout=50
    )
    names, signatures = result.stdout.splitlines()
    assert names == str(sorted(ag.__all__))
    expected = [
        str(inspect.signature(getattr(ag, n)))
        for n in sorted(ag.__all__)
        if inspect.isfunction(getattr(ag, n))
    ]
    assert signatures == str(expected)


def test_public_error_keeps_class_attributes_and_message() -> None:
    """Given a pyo3-like error, when made public, then class name, attributes and text stay."""
    native = type("InvalidInputError", (Exception,), {})("bad pitch")
    vars(native).update(status=257, name="pitch")
    public = ag._public_error(native)  # noqa: SLF001 (the mapping under test)
    assert type(public) is _errors.InvalidInputError
    assert vars(public) == vars(native)
    assert str(public) == str(native)


def test_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, when read, then maturin builds the pyo3 module with abi3."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmarchgeom._native_pyo3"
    assert any(f.startswith("pyo3/abi3") for f in maturin["features"])
    cargo = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8")
    assert re.search(r'pyo3 = \{ version = "=0\.30\.1", features = \[[^]]*"abi3-py311"', cargo)


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, when read, then maturin-action builds the old platforms, no publish."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "PyO3/maturin-action@e83996d129638aa358a18fbd1dfb82f0b0fb5d3b" in text
    for runner in ("ubuntu-24.04", "ubuntu-24.04-arm", "macos-13", "macos-14", "windows-2022"):
        assert f"os: {runner}," in text, runner
    code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    assert "secrets" not in code
    assert not re.search(r"publish|upload|twine", code.replace("upload-artifact", ""), re.I)


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmarchgeom._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled", text)
    assert re.search(r"call overhead", text, re.I)
