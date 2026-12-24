# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel: pyo3 module in use, ctypes fallback, wheel contents, workflow and docs.

Plain pytest (owner rule 0 of 2026-12-07: this project has no pytest-bdd). The tests that need the
installed wheel run in the wheel step of tools/gate.sh, which sets `RICEMATH_ARCH_GEOM_WHEEL` to the
built wheel; elsewhere they are skipped.
"""

from __future__ import annotations

import importlib.util
import inspect
import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import patch

import pyrmatharchgeom as ag
import pytest
from pyrmatharchgeom import _errors
from pyrmatharchgeom._functions import FUNCTIONS

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("RICEMATH_ARCH_GEOM_WHEEL")
PYO3_NAMES = ("pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length")
installed = pytest.mark.skipif(not WHEEL, reason="RICEMATH_ARCH_GEOM_WHEEL is not set")


@installed
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then `_native_pyo3` is the compiled module."""
    module = ag.NATIVE_PYO3
    assert module is not None
    assert module.__name__ == "pyrmatharchgeom._native_pyo3"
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
    with pytest.raises(_errors.InvalidInputError) as ctypes_info:
        FUNCTIONS["slope_factor"](-1.0)
    assert vars(info.value) == vars(ctypes_info.value)
    assert str(info.value) == str(ctypes_info.value)


@installed
def test_wheel_contents() -> None:
    """Given the built wheel, when listed, then it holds the pyo3 module and the ctypes layer."""
    names = zipfile.ZipFile(WHEEL or "").namelist()
    assert any(
        re.fullmatch(r"pyrmatharchgeom/_native_pyo3\.(abi3\.so|pyd)", n) for n in names
    )
    for part in (
        "__init__.py",
        "_native.py",
        "_functions.py",
        "_errors.py",
        "py.typed",
    ):
        assert "pyrmatharchgeom/" + part in names, part
    assert any(n.startswith("pyrmatharchgeom/_lib/") for n in names)
    assert "-abi3-" in Path(WHEEL or "").name


def fresh_package(name: str) -> ModuleType:
    """Import the package files again as `name`, with `name._native_pyo3` blocked."""
    folder = Path(ag.__file__).parent
    spec = importlib.util.spec_from_file_location(
        name, folder / "__init__.py", submodule_search_locations=[str(folder)]
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    sys.modules[name + "._native_pyo3"] = None  # type: ignore[assignment]
    spec.loader.exec_module(module)
    return module


def signatures(module: ModuleType) -> dict[str, inspect.Signature]:
    """Return the signature of each public callable that is not a class."""
    return {
        n: inspect.signature(getattr(module, n))
        for n in module.__all__
        if callable(getattr(module, n)) and not isinstance(getattr(module, n), type)
    }


def test_fallback_to_the_ctypes_layer() -> None:
    """Given `_native_pyo3` cannot be imported, when imported, then ctypes serves the same names."""
    with patch.dict(sys.modules):
        fallback = fresh_package("pyrmatharchgeom_fallback")
        assert fallback.NATIVE_PYO3 is None
        assert not hasattr(fallback.pitch_angle, "__wrapped__")
        assert sorted(fallback.__all__) == sorted(ag.__all__)
        assert signatures(fallback) == signatures(ag)
        error_names = [n for n in ag.__all__ if n.endswith("Error")]
        assert [getattr(fallback, n).__name__ for n in error_names] == error_names


def test_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, when read, then maturin builds the pyo3 module with abi3."""
    data = tomllib.loads(
        (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    )
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmatharchgeom._native_pyo3"
    assert any(f.startswith("pyo3/abi3") for f in maturin["features"])
    cargo = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8")
    assert re.search(
        r'pyo3 = \{ version = "=0\.30\.1", features = \[[^]]*"abi3-py311"', cargo
    )


def test_workflow_builds_and_publishes_on_py_tags() -> None:
    """Given wheels.yml, when read, then maturin builds the platforms and publish is tag-gated."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "maturin build --release --locked" in text
    runners = (
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    )
    for runner in runners:
        assert f"os: {runner}," in text, runner
    code = "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith("#")
    )
    assert "secrets" not in code
    assert 'tags: ["py-v*"]' in code
    assert "refs/tags/py-v" in code
    assert "pypa/gh-action-pypi-publish@" in code
    assert code.count("id-token: write") == 1


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmatharchgeom._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled", text)
    assert re.search(r"call overhead", text, re.IGNORECASE)
