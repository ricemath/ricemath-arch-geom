# Copyright (c) 2026 Kevin J. Rice
"""tools/gen_keep.py: keep.rs lists every exported C function of the headers."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


def load_generator() -> ModuleType:
    """Return the module of tools/gen_keep.py."""
    spec = importlib.util.spec_from_file_location("gen_keep", ROOT / "tools" / "gen_keep.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_keep_rs_lists_every_exported_function() -> None:
    """Given the C headers, when keep.rs is made, then it equals the file in the repository."""
    generator = load_generator()
    names = generator.exported_names()
    assert len(names) > 200
    text = (ROOT / "python" / "pyo3" / "src" / "keep.rs").read_text(encoding="utf-8")
    assert generator.render(names) == text


def test_a_missing_function_makes_the_check_fail() -> None:
    """Given a new C function, when it is not in keep.rs, then the generated text differs."""
    generator = load_generator()
    names = generator.exported_names()
    text = (ROOT / "python" / "pyo3" / "src" / "keep.rs").read_text(encoding="utf-8")
    assert generator.render([*names, "rm_archgeom_new_function"]) != text
