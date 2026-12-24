# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme: its example, its links, its text and the package metadata."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmatharchgeom as ag

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))[
    "project"
]


def test_every_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the readme, when each Python block runs, then it prints the text block after it."""
    pattern = r"```python\n((?:(?!```).)+)```\n\n```text\n((?:(?!```).)*)```"
    pairs = re.findall(pattern, README, re.DOTALL)
    functions = set(re.findall(r"^### `(\w+)`$", README, re.MULTILINE))
    assert len(pairs) > len(functions) > 30
    for index, (code, expected) in enumerate(pairs):
        example = tmp_path / f"example_{index}.py"
        example.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(io.StringIO()) as output:
            runpy.run_path(str(example))
        assert output.getvalue() == expected, code


def test_sections_are_in_order() -> None:
    """Given the readme, when read, then the title and the sections are in order."""
    assert README.startswith("# pyrmatharchgeom\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmatharchgeom" in README


def test_each_function_has_a_full_section() -> None:
    """Given the readme, when compared with the package, then each function has its parts."""
    names = sorted(
        name
        for name in ag.__all__
        if name.islower() and not name.endswith("_f32") and callable(getattr(ag, name))
    )
    assert len(names) == 41
    for name in names:
        match = re.search(
            rf"^### `{name}`\n(.*?)(?=^#{{2,3}} )", README, re.MULTILINE | re.DOTALL
        )
        assert match, name
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            assert f"**{label}:**" in match[1], (name, label)
        assert f"`{name}_f32`" in match[1]
        assert f"(#{name})" in README


def test_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one starts with https."""
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links), links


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
