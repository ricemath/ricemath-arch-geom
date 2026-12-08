# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme: its example, its links, its text and the package metadata."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]


def test_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the readme, when its first Python block runs, then it prints the next text block."""
    match = re.search(r"```python\n(.+?)```.*?```text\n(.+?)```", README, re.DOTALL)
    assert match, "missing example or output block"
    example = tmp_path / "example.py"
    example.write_text(match[1], encoding="utf-8")
    with contextlib.redirect_stdout(io.StringIO()) as output:
        runpy.run_path(str(example))
    assert output.getvalue() == match[2]


def test_sections_are_in_order() -> None:
    """Given the readme, when read, then the title and the sections are in order."""
    assert README.startswith("# pyrmatharchgeom\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmatharchgeom" in README


def test_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one starts with https."""
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    assert all(link.startswith("https://") for link in links), links


def test_text_has_no_repository_work_notes() -> None:
    """Given the readme, when read, then it has no text about the work on the repository."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name `UnknownError` holds "ownE".
        assert text not in README


def test_metadata_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme, a description and the URLs."""
    assert PROJECT["readme"] == "README.md"
    assert len(PROJECT["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(PROJECT["urls"])
