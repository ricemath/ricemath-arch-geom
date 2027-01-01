# Copyright (c) 2026 Kevin J. Rice
"""Check that the worked examples page's Python blocks print their documented results."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
from pathlib import Path

import pytest

REPOSITORY = Path(__file__).resolve().parents[2]
DOCS = REPOSITORY / "docs"
PAGE = DOCS / "pages" / "examples.md"


def test_each_example_runs_and_prints_its_documented_result(tmp_path: Path) -> None:
    """Given the examples page, when its Python blocks run, then each matches its result."""
    if not DOCS.exists():
        pytest.skip("docs/ is absent from this installed or unpacked package")
    assert PAGE.is_file(), f"worked examples page is absent: {PAGE}"

    page = PAGE.read_text(encoding="utf-8")
    sections = re.findall(r"^## (.+)$([\s\S]*?)(?=^## |\Z)", page, re.MULTILINE)
    assert sections, "worked examples page has no examples"

    for index, (heading, section) in enumerate(sections):
        python_blocks = re.findall(r"```python\n([\s\S]*?)```", section)
        rust_blocks = re.findall(r"```rust\n([\s\S]*?)```", section)
        text_blocks = re.findall(r"```text\n([\s\S]*?)```", section)
        assert not rust_blocks or python_blocks, f"{heading}: Rust example has no Python block"
        assert python_blocks, f"{heading}: example has no Python block"
        assert text_blocks, f"{heading}: example has no documented result block"

        example = tmp_path / f"example_{index}.py"
        example.write_text(python_blocks[0], encoding="utf-8")
        try:
            with contextlib.redirect_stdout(io.StringIO()) as output:
                runpy.run_path(str(example))
        except Exception as error:
            pytest.fail(f"{heading}: Python block raised {type(error).__name__}: {error}")
        assert output.getvalue() == text_blocks[0], heading
