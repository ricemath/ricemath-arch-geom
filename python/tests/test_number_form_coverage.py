# Copyright (c) 2026 Kevin J. Rice
"""Every table form is callable with its example or has a binding-specific reason."""

from __future__ import annotations

import ast
import csv
import dataclasses
import operator
import re
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmatharchgeom as ag
import pytest
from pyrmatharchgeom._number_forms import FORMS

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as source:
    ROWS = list(csv.DictReader(source, delimiter="\t"))
PAGE = (
    (ROOT / "python/README.md")
    .read_text(encoding="utf-8")
    .split("## Number types\n")[1]
    .split("## Accuracy")[0]
)
OPERATORS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
}


def _example(text: str) -> object:
    """Read the table's numeric Rust example notation using a restricted AST interpreter."""
    text = re.sub(r"&|_f64", "", text)
    text = re.sub(r"\[([\d.]+); (\d+)\]", lambda m: "[" + ",".join([m[1]] * int(m[2])) + "]", text)
    text = text.replace("RoofKind::Gable", "GABLE")
    text = re.sub(
        r"(\w+) \{([^{}]+)\}", lambda m: m[1] + "(" + re.sub(r"(\w+):", r"\1=", m[2]) + ")", text
    )

    def read(node: ast.AST) -> object:
        if isinstance(node, ast.Constant):
            return node.value
        if isinstance(node, (ast.List, ast.Tuple)):
            return [read(n) for n in node.elts]
        if isinstance(node, ast.BinOp):
            return OPERATORS[type(node.op)](read(node.left), read(node.right))
        if isinstance(node, ast.Name) and node.id == "GABLE":
            return ag.RoofKind.GABLE
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
            cls = getattr(ag, node.func.id)
            return cls(**{kw.arg: read(kw.value) for kw in node.keywords})
        raise AssertionError(ast.dump(node))

    return read(ast.parse("(" + text + ",)", mode="eval").body)


def _map(value: object, convert: Callable) -> object:
    """Convert only real fields, preserving discrete counts and roof kinds."""
    if isinstance(value, ag.RoofKind):
        return value
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return dataclasses.replace(
            value,
            **{
                f.name: _map(getattr(value, f.name), convert)
                for f in dataclasses.fields(value)
                if f.name not in {"columns", "rows"}
            },
        )
    if isinstance(value, list):
        return [_map(x, convert) for x in value]
    return convert(value)


@pytest.mark.parametrize("row", [r for r in ROWS if r["f64"] != "-"], ids=lambda r: r["function"])
def test_each_table_example(row: dict[str, str]) -> None:
    """Given each table row, when its forms run, then results agree or the page explains absence."""
    name = row["function"]
    if not hasattr(ag, name):
        assert f"`{name}`" in PAGE
        return
    assert name in FORMS
    real, ratio, single = FORMS[name]
    assert ratio == row["ratio"]
    assert single == (row["f32"] != "-")
    if not row["example"]:
        assert f"`{name}`" in PAGE
        return
    args = _example(row["example"])
    # grid_volume's first Python argument is columns; Rust puts the heights first.
    if name == "grid_volume":
        args[0], args[1] = args[1], args[0]
    plain = getattr(ag, name)
    expected = plain(*args)
    if single:
        numpy = pytest.importorskip("numpy")
        values = [_map(x, numpy.float32) for x in args]
        if name == "grid_volume":
            values[0] = args[0]
        assert plain(*values) == getattr(ag, name + "_f32")(*values)
    if ratio == "-":
        return
    if len(real) != len(args) and name != "roof_areas":
        assert f"`{name}`" in PAGE
        return
    exact_args = [_map(x, Fraction) for x in args]
    result = plain(*exact_args)
    assert result == pytest.approx(expected) if isinstance(result, Fraction) else result == expected
    if ratio == "exact":
        assert isinstance(result, Fraction)
    # An integer in every integral position also exercises mixed dispatch for fractional examples.
    integer_args = [_map(x, lambda v: int(v) if float(v).is_integer() else float(v)) for x in args]
    assert plain(*integer_args) == expected
