# Copyright (c) 2026 Kevin J. Rice
"""Check the Python document against its runnable example and public API."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_arch_geom as ag

ROOT = Path(__file__).resolve().parents[2]


def expected_block(document: str, example: str) -> str:
    """Read the nonempty text block immediately following the example marker."""
    marker = f"<!-- expected output of {example} -->"
    match = re.search(re.escape(marker) + r"\s*```text\n(.+?)\n```", document, re.DOTALL)
    assert match, f"missing nonempty expected output: {example}"
    assert match[1].strip(), "empty expected output"
    return match[1] + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == expected_block(c_document, "capi/examples/example.c")
    completed = subprocess.run(  # no shell; execute only this repository example
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert completed.stderr == ""
    assert completed.stdout == expected


def test_document_covers_public_api_and_required_sections() -> None:
    """Given the document, when inspected, then every public name and section is present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    names = set(re.findall(r"`(\w+)`", "\n".join(line for line in api.splitlines() if line.startswith("|"))))
    assert set(ag.__all__) <= names, set(ag.__all__) - names
    for name in ag.__all__:
        if name[0].islower():
            assert f"`rm_archgeom_{name}`" in api
