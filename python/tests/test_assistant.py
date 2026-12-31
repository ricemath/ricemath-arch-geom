# Copyright (c) 2026 Kevin J. Rice
"""Assistant catalog delivery through source packages and installed wheels."""

import json
import runpy
from importlib.resources import files
from pathlib import Path

import pyrmatharchgeom as ag


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when opened as a resource, then its catalog equals the docs."""
    resource = files("pyrmatharchgeom").joinpath("assistant.json").read_bytes()
    root = Path(__file__).resolve().parents[2]
    assert resource == (root / "docs/assistant/functions.json").read_bytes()
    assert json.loads(resource)["library"] == "pyrmatharchgeom"


def test_checker_rejects_missing_entries_bad_examples_and_unmatched_questions() -> None:
    """Given broken catalog data, when checked, then coverage, examples and search fail."""
    root = Path(__file__).resolve().parents[2]
    checker = runpy.run_path(str(root / "tools/check_assistant.py"))
    data = json.loads(files("pyrmatharchgeom").joinpath("assistant.json").read_text())
    questions = [
        line.split("\t")
        for line in (root / "docs/assistant/questions.tsv").read_text(encoding="utf-8").splitlines()
    ]
    functions = checker["public"](ag)
    assert not checker["check"](data, questions, functions)
    assert not checker["self_test"](data, questions, functions)
    for index, entry in enumerate(data["functions"]):
        lost = {**data, "functions": data["functions"][:index] + data["functions"][index + 1 :]}
        assert f"{entry['function']}: no entry" in checker["check"](lost, questions, functions)


def test_records_are_objects_and_forms_are_not_separate_entries() -> None:
    """Given Python records and numeric forms, when cataloged, then fields and bases are kept."""
    data = json.loads(files("pyrmatharchgeom").joinpath("assistant.json").read_text())
    entries = {e["function"]: e for e in data["functions"]}
    assert all(form not in entries for e in entries.values() for form in e["forms"])
    assert isinstance(entries["stair_design"]["example"]["result"], dict)
    assert isinstance(entries["hip_roof_framing"]["example"]["result"][0], dict)
    assert isinstance(entries["window_grid_shade"]["example"]["result"]["cells"], list)
    assert "cast" not in entries
    assert "pair" not in entries
