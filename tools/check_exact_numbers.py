# Rule: in the files of tools/exact_scope.txt an exact number is a fraction of two integers,
# never rounded decimal text. A decimal literal passes when its value is an integer or has a
# power of two as denominator, or when a mark is on its line: `// cited: SOURCE` (measured
# number), `// cited-begin: SOURCE` ... `// cited-end`, `// exact-ok: REASON` (tolerance or
# limit), `// exact-ok-begin: REASON` ... `// exact-ok-end` (table of constants of a formula).
# A mark with no text stops the check. Run: python3 -I tools/check_exact_numbers.py [--self-test]
"""Check that new decimal literals in the scoped Rust files stay exact."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
MARKS = ("cited", "exact-ok")
SKIP = re.compile(
    r"//[^\n]*"
    r"|/\*"
    r'|b?r(?P<h>#*)"'
    r'|b?"(?:[^"\\]|\\.)*"'
    r"|b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\])'",
    re.DOTALL,
)
NUMBER = re.compile(
    r"0[xob][0-9a-fA-F_]*[a-zA-Z0-9_]*"
    r"|(?P<int>[0-9][0-9_]*)"
    r"(?P<frac>\.(?![.A-Za-z_])[0-9_]*)?"
    r"(?P<exp>[eE][+-]?[0-9_]*[0-9][0-9_]*)?"
    r"(?P<suf>[a-zA-Z_][a-zA-Z0-9_]*)?"
)
IDENT = re.compile(r"[A-Za-z0-9_]")


def blank(text: str) -> str:
    """Return the text with every non-newline character replaced by a space."""
    return re.sub(r"[^\n]", " ", text)


def block_end(text: str, pos: int) -> int:
    """Return the index after the nested block comment that starts at pos."""
    depth = 0
    while pos < len(text):
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
            pos += 2
        elif pair == "*/":
            depth -= 1
            pos += 2
            if depth == 0:
                return pos
        else:
            pos += 1
    return pos


def skip_end(text: str, match: re.Match[str]) -> int:
    """Return the end index of the comment or literal that match starts."""
    if match.group(0) == "/*":
        return block_end(text, match.start())
    if match.group("h") is not None:
        close = '"' + match.group("h")
        found = text.find(close, match.end())
        return len(text) if found < 0 else found + len(close)
    return match.end()


def split_code(text: str) -> tuple[str, dict[int, str]]:
    """Return the code with comments and literals blanked, and the `//` comment of each line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    pos = 0
    while True:
        match = SKIP.search(text, pos)
        if match is None:
            out.append(text[pos:])
            break
        out.append(text[pos : match.start()])
        end = skip_end(text, match)
        if match.group(0).startswith("//"):
            comments[text.count("\n", 0, match.start()) + 1] = match.group(0)[2:].strip()
        out.append(blank(text[match.start() : end]))
        pos = end
    return "".join(out), comments


def cut_tests(text: str) -> str:
    """Return the text before the first line that is `#[cfg(test)]`."""
    lines = text.split("\n")
    for number, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:number])
    return text


def literal_value(match: re.Match[str]) -> Fraction | None:
    """Return the value of a decimal literal, or None when it is not a decimal literal."""
    frac, exp, suf = match.group("frac"), match.group("exp"), match.group("suf")
    float_suffix = suf is not None and re.fullmatch(r"_*f(32|64)", suf) is not None
    if frac is None and exp is None and not float_suffix:
        return None
    if suf is not None and not float_suffix:
        return None
    digits = match.group("int").replace("_", "") + (frac or ".").replace("_", "")[1:]
    value = Fraction(int(digits), 10 ** len((frac or ".").replace("_", "")[1:]))
    if exp is not None:
        power = int(exp[1:].replace("_", ""))
        value *= Fraction(10) ** power
    return value


def is_exact(value: Fraction) -> bool:
    """Return True when the denominator of value is a power of two."""
    den = value.denominator
    return den & (den - 1) == 0


def find_literals(line: str) -> list[tuple[str, Fraction]]:
    """Return the decimal literals of one code line with their values."""
    found: list[tuple[str, Fraction]] = []
    pos = 0
    while pos < len(line):
        match = NUMBER.search(line, pos)
        if match is None:
            break
        start = match.start()
        before = line[start - 1] if start else " "
        if IDENT.match(before) and not before.isdigit() or (before.isalpha() or before == "_"):
            pos = match.end()
        elif before == "." and line[start - 2 : start] != "..":
            pos = start + len(match.group("int") or match.group(0))
        else:
            value = literal_value(match) if match.group("int") else None
            if value is not None:
                found.append((match.group(0), value))
            pos = match.end()
    return found


def mark_of(comment: str) -> tuple[str, str] | None:
    """Return (kind, text) when the comment starts with a mark, else None."""
    for base in MARKS:
        for suffix in (":", "-begin:", "-end"):
            head = base + suffix
            if comment.startswith(head):
                return base + suffix.rstrip(":"), comment[len(head) :].strip()
    return None


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the text of one file."""
    code, comments = split_code(cut_tests(text))
    errors: list[str] = []
    active: set[str] = set()
    for number, line in enumerate(code.split("\n"), start=1):
        mark = mark_of(comments.get(number, ""))
        kind = mark[0] if mark else ""
        if mark and kind.endswith(("-begin", "")) and not mark[1] and kind != "cited-end":
            if not kind.endswith("-end"):
                errors.append(f"{name}:{number}: mark {kind} has no text")
        if kind.endswith("-begin"):
            active.add(kind[: -len("-begin")])
        if kind.endswith("-end"):
            active.discard(kind[: -len("-end")])
        marked = bool(active) or (mark is not None and kind in MARKS and bool(mark[1]))
        for literal, value in find_literals(line):
            if not is_exact(value) and not marked:
                errors.append(
                    f"{name}:{number}: literal {literal} is not exact; use a fraction or mark"
                )
    return errors


def self_test() -> int:
    """Run the in-memory cases and return the exit code."""
    passes = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 0xFF 0b1 0o7 1_000",
        "pair.0 + pair.1.0\n1..2\n1.max(2)\n3u8",
        'let a = "0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */\nlet b = r#"0.3"#;',
        "3f64 + 2_f32 + 1_000.5",
        "fn a() {}\n#[cfg(test)]\nconst X: f64 = 0.3;",
        "fn f<'a>(x: &'a f64) {}",
        "let c = '\\''; let d = 'x';",
    ]
    fails = [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:\n0.1",
        "// cited-end\n0.1",
        "0.1; // note: cited: x",
    ]
    bad = [f"pass case: {c!r}" for c in passes if check_text("t", c)]
    bad += [f"fail case: {c!r}" for c in fails if not check_text("t", c)]
    line = check_text("f.rs", "fn a() {}\nconst X: f64 = 0.3333333333333333;")
    expect = "f.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if line != [expect]:
        bad.append(f"message: {line!r}")
    for item in bad:
        print(item)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def check_scope() -> int:
    """Check each file of the scope and return the exit code."""
    scope = Path(SCOPE)
    if not scope.is_file():
        print(f"{SCOPE}: not a file")
        return 1
    errors: list[str] = []
    for raw in scope.read_text(encoding="utf-8").split("\n"):
        name = raw.strip()
        if not name:
            continue
        path = Path(name)
        if not path.is_file():
            print(f"{SCOPE}: {name} is not a file")
            return 1
        errors += check_text(name, path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    if argv == ["--self-test"]:
        return self_test()
    return check_scope()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
