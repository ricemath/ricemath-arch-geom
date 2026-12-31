"""Write the number forms of each public function: `name_f32` and `name_ratio`, and their list.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules (`sizes` is src/sizes.rs)
  --check [--complete]  compare the files with the code (complete: each module has a list)
  --join                write docs/number-forms.tsv from the lists of the modules

A person edits only docs/number-forms/MODULE.tsv, and there only these columns:
  formula  the exact formula, when the function has only + - * / and whole powers and no cases:
           `8 * size / (rate * use)`. `name_ratio` then gives a `Fraction`. Without a formula it
           gives the `f64` result of the plain function.
  example  arguments of the plain function that give a result: `4e12, 1e9, 0.8`, `&[1.0, 2.0], 3`,
           `&mut [0.0; 3]`, `()` for no argument. The generated tests use them.
  reason   why a form is missing, for example `uncertain: the result is a whole number`.
           To switch a form off, write `-` in its column and a reason.
A line `# expect: clippy::similar_names` below the first line puts this lint exception in the file.
A cell with `?` needs a person. The tool writes src/generated/MODULE.rs and the other columns.
"""

from __future__ import annotations

import ast
import re
import sys
from fractions import Fraction
from functools import cache
from operator import add, mul, sub, truediv
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<(?:[^(]|\([^()]*\))*?>)?\(", re.MULTILINE)
WHOLE = {"u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"}
KNOWN = {"Result", "Option", "Error", "Some", "None", "Self"}
METHODS = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div"}
EXACT = {ast.Add: add, ast.Sub: sub, ast.Mult: mul, ast.Div: truediv}
BIG = "9_007_199_254_740_993_i64"
LIMIT = 2**63
WIDTH = 100


class Param(NamedTuple):
    """One parameter: its name, its type with `f64` for a generic number, and its kind."""

    name: str
    type: str
    kind: str


class Function(NamedTuple):
    """One public function of a module."""

    name: str
    params: list[Param]
    result: str
    generic: bool
    docs: str

    def reals(self) -> list[Param]:
        """Return the parameters that take a real number."""
        return [p for p in self.params if p.kind in ("real", "list")]


def split_top(text: str) -> list[str]:
    """Split at the commas that are outside of all brackets."""
    parts, depth = [""], 0
    for ch in text.replace("->", "\0"):
        depth += (ch in "<[({") - (ch in ">])}")
        if ch == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += ch
    return [p.strip().replace("\0", "->") for p in parts if p.strip()]


def closing(text: str, start: int) -> int:
    """Return the place after the bracket that closes the bracket before `start`."""
    depth = 1
    while depth and start < len(text):
        depth += (text[start] in "([{ ") - (text[start] in ")]} ")
        start += 1
    return start


def kind_of(type_: str) -> str:
    """Return how a form handles a parameter of this type."""
    if type_ == "f64":
        return "real"
    if type_ == "&[f64]":
        return "list"
    if type_ == "&mut [f64]":
        return "out"
    if type_ in WHOLE:
        return "whole"
    return "other" if re.search(r"\bf64\b|\bFn", type_) else "same"


@cache
def names_of(root: Path) -> set[str]:
    """Return each word and each `fn NAME` in src/, without comments and generated files."""
    files = [p for p in root.rglob("*.rs") if p.parent.name != "generated"]
    code = "\n".join(re.sub(r"//[^\n]*", "", p.read_text(encoding="utf-8")) for p in files)
    return set(re.findall(r"\w+", code)) | set(re.findall(r"\bfn \w+", code))


def read_module(module: str) -> list[Function]:
    """Return the public functions of a module, without the forms of a function."""
    names = names_of(ROOT / "src")
    text = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    found = []
    for m in FUNCTION.finditer(text):
        if FORM.search(m[1]) and "fn " + FORM.sub("", m[1]) in names:
            continue
        end = closing(text, m.end())
        result = re.match(r"\s*(?:->\s*(.*?))?\s*(?:where\b.*?)?\{", text[end:], re.DOTALL)
        number = re.search(r"\b([A-Z]\w*)\s*:\s*[\w:]*(?:Float|Real|Scalar)\b", m[2] or "")
        params = []
        for part in split_top(text[m.end() : end - 1]):
            name, type_ = (" ".join(x.split()) for x in part.split(":", 1))
            type_ = re.sub(rf"\b{number[1]}\b", "f64", type_) if number else type_
            params.append(Param(name.removeprefix("mut "), type_, kind_of(type_)))
        out = " ".join((result[1] or "()").split()) if result else "()"
        out = re.sub(rf"\b{number[1]}\b", "f64", out) if number else out
        docs = text[: m.start()].rsplit("\n\n", 1)[-1]
        found.append(Function(m[1], params, out, bool(number), docs))
    return found
