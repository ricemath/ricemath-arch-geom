# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the pyo3 error classes equal the ctypes ones."""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import re
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmatharchgeom as ag
import pytest
from pyrmatharchgeom import _errors, _native

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).resolve().parent / "features" / "pyo3_errors.feature"
PACKAGE = ROOT / "python" / "pyo3"
MODULE = "pyrmatharchgeom._native_pyo3"
NATIVE = Path(
    os.environ.get(
        "RICEMATH_ARCH_GEOM_PYO3",
        PACKAGE / "target" / "debug" / "lib_native_pyo3.so",
    ),
)
CLASSES = (
    "ArchGeomError",
    "InvalidInputError",
    "NotFiniteError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
# Each kind of the ctypes layer, two codes with an argument position, and one unknown kind.
STATUSES = (1, 2, 3, 4, 5, 1 + 256, 3 + 2 * 256, 9)
# The field name and reason given with each status.
FIELD = "rise"
REASON = "must be finite and >= 0"
PROTECTED = ("src/", "capi/", "wasm/", "tests/fixtures/")
_LOADED: list[ModuleType] = []


def native() -> ModuleType:
    """Load the built pyo3 extension once under its package name."""
    if not _LOADED:
        if not NATIVE.is_file():
            pytest.skip(f"pyo3 module not built: {NATIVE}")
        loader = importlib.machinery.ExtensionFileLoader(MODULE, str(NATIVE))
        spec = importlib.util.spec_from_file_location(MODULE, NATIVE, loader=loader)
        assert spec is not None
        module = importlib.util.module_from_spec(spec)
        loader.exec_module(module)
        _LOADED.append(module)
    return _LOADED[0]


def base_names(cls: type) -> tuple[str, ...]:
    """Name each base class with its module, so that a package class and a builtin differ."""
    return tuple(
        base.__name__ if base.__module__ in {MODULE, _errors.__name__} else repr(base)
        for base in cls.__bases__
    )


def ctypes_error(status: int, field: str, reason: str) -> _errors.ArchGeomError:
    """Return the error that the ctypes layer raises for a status and detail."""
    detail = _native.Detail(code=status, field=field.encode(), reason=reason.encode())
    with pytest.raises(_errors.ArchGeomError) as info:
        _errors.check(status, detail)
    return info.value


def same_error(left: BaseException, right: BaseException) -> None:
    """Check class name, attributes and message of two errors."""
    assert type(left).__name__ == type(right).__name__
    assert vars(left) == vars(right)
    assert str(left) == str(right)


def test_feature_scenarios_have_tests() -> None:
    """Each scenario of the feature file has the test function of its name."""
    names = re.findall(r"^\s*Scenario: (.+)$", FEATURE.read_text(encoding="utf-8"), re.MULTILINE)
    assert len(names) == 5
    for name in names:
        assert callable(globals().get("test_" + name.replace(" ", "_")))


def test_native_module_builds_and_imports() -> None:
    """The cdylib is the abi3-py311 module pyrmatharchgeom._native_pyo3."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert pyo3["features"] == ["extension-module"]
    features = manifest["features"]
    assert features["default"] == ["abi3"]
    assert features["abi3"] == ["pyo3/abi3-py311"]
    assert features["free-threaded"] == []
    assert manifest["dependencies"]["ricemath-arch-geom"] == {"path": "../.."}
    assert manifest["dependencies"]["ricemath-arch-geom-capi"] == {"path": "../../capi"}
    assert (PACKAGE / "Cargo.lock").is_file()
    module = native()
    assert module.__name__ == MODULE
    assert b"PyInit__native_pyo3" in NATIVE.read_bytes()


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """The root workspace excludes python/pyo3 and both manifests have the same lint tables."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    assert "python/pyo3" not in root["workspace"]["members"]
    assert root["workspace"]["lints"] == package["workspace"]["lints"]
    assert package["lints"] == {"workspace": True}
    assert set(package["workspace"]) == {"lints"}


def test_error_classes_match_the_ctypes_layer() -> None:
    """Each class has the same name, bases, attributes, status number and doc in both layers."""
    module = native()
    for name in CLASSES:
        ours = getattr(module, name)
        theirs = getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == MODULE
        assert base_names(ours) == base_names(theirs)
        assert ours.kind_value == theirs.kind_value
        assert ours.__doc__ == theirs.__doc__
        assert issubclass(ours, Exception)
    assert issubclass(module.InvalidInputError, ValueError)
    assert issubclass(module.NotFiniteError, ArithmeticError)
    for status in STATUSES:
        with pytest.raises(module.ArchGeomError) as info:
            module.check_status(status, FIELD, REASON)
        assert set(vars(info.value)) == set(vars(ctypes_error(status, FIELD, REASON)))


def test_each_status_maps_to_the_ctypes_class() -> None:
    """A status and a real core error give the class, attributes and message of ctypes."""
    module = native()
    module.check_status(0, "", "")
    for status in STATUSES:
        with pytest.raises(module.ArchGeomError) as info:
            module.check_status(status, FIELD, REASON)
        expected = ctypes_error(status, FIELD, REASON)
        same_error(info.value, expected)
        assert type(info.value).kind_value == type(expected).kind_value
    assert type(ctypes_error(9, "", "")).__name__ == "UnknownError"
    cases = (
        ("invalid_input", lambda: ag.pitch_angle(-1.0, 1.0)),
        ("not_finite", lambda: ag.rafter_length(1e308, 1e308)),
    )
    for case, call in cases:
        with pytest.raises(module.ArchGeomError) as ours:
            module.raise_core_error(case)
        with pytest.raises(_errors.ArchGeomError) as theirs:
            call()
        same_error(ours.value, theirs.value)


def test_file_set_is_kept() -> None:
    """The root workspace table only adds the exclude; a given changed-file list keeps the set.

    The list comes from RICEMATH_ARCH_GEOM_CHANGED_FILES (one path per line), for example the
    output of `git diff --name-only <row base>`.
    """
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert set(root["workspace"]) == {"members", "exclude", "lints"}
    assert root["workspace"]["members"] == ["capi", "wasm"]
    changed = os.environ.get("RICEMATH_ARCH_GEOM_CHANGED_FILES")
    if changed is None:
        pytest.skip("RICEMATH_ARCH_GEOM_CHANGED_FILES is not set")
    for path in changed.split():
        assert not path.startswith(PROTECTED), path
