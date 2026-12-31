# Copyright (c) 2026 Kevin J. Rice
"""Assistant catalog delivery through source packages and installed wheels."""

import json
from importlib.resources import files
from pathlib import Path


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when opened as a resource, then its catalog equals the docs."""
    resource = files("pyrmatharchgeom").joinpath("assistant.json").read_bytes()
    root = Path(__file__).resolve().parents[2]
    assert resource == (root / "docs/assistant/functions.json").read_bytes()
    assert json.loads(resource)["library"] == "pyrmatharchgeom"
