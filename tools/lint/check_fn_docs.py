"""Require Usage, Examples, See also, and Result Errors sections on public functions.

Run with python3 -I tools/lint/check_fn_docs.py; --self-test checks rejection cases.
Only unrestricted pub functions (including qualified functions and methods) under src/
are checked. Trait declarations and restricted visibility are outside this rule.
"""

from __future__ import annotations

import pathlib
import re
import sys

FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+\w+")
RESULT = re.compile(r"->\s*(?:\w+\s*::\s*)*Result\s*<")
TOKEN = re.compile(
    r'//[^\n]*|/\*|\*/|(?:b|c)?r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\'|[^/"\']+',
    re.DOTALL,
)
REQUIRED = ("Usage", "Examples", "See also")


def code_only(source: str) -> str:
    """Mask comments and literals, preserving offsets and newlines."""
    parts = []
    depth = 0
    for match in TOKEN.finditer(source):
        token = match.group()
        if token == "/*":
            depth += 1
        hidden = depth > 0 or token.startswith(('//', '"', "'", 'b"', 'c"', 'r', 'br', 'cr'))
        # A raw-string prefix only hides a token that actually contains its quote.
        if depth == 0 and not token.startswith(("//", '"', "'")) and '"' not in token:
            hidden = False
        parts.append((match.start(), match.end(), hidden))
        if token == "*/" and depth:
            depth -= 1
    code = list(source)
    for start, end, hidden in parts:
        if hidden:
            code[start:end] = ["\n" if c == "\n" else " " for c in source[start:end]]
    return "".join(code)


def preceding_docs(source: str, code: str, start: int) -> list[str]:
    """Read attached line docs, skipping whitespace and balanced item attributes."""
    end = start
    while True:
        end = len(code[:end].rstrip())
        if not end or code[end - 1] != "]":
            break
        depth = 1
        pos = end - 1
        while pos and depth:
            pos -= 1
            depth += (code[pos] == "]") - (code[pos] == "[")
        if not pos or code[pos - 1] != "#":
            break
        end = pos - 1
    # Masked comments are whitespace too: use the original source to retain docs.
    prefix = source[:end].splitlines()
    docs = []
    for line in reversed(prefix):
        text = line.strip()
        if not text:
            continue
        if not text.startswith("///") or text.startswith("////"):
            break
        docs.append(text[3:].strip())
    return list(reversed(docs))


def sections(docs: list[str]) -> set[str]:
    """Find level-one headings outside fenced examples."""
    found = set()
    fence = ""
    for line in docs:
        if line.startswith(("```", "~~~")):
            marker = line[:3]
            if not fence:
                fence = marker
            elif fence == marker:
                fence = ""
        elif not fence and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def check_source(source: str, label: str) -> list[str]:
    """Return file:line diagnostics for missing public function sections."""
    code = code_only(source)
    faults = []
    for match in FUNCTION.finditer(code):
        start = match.start()
        signature = re.split(r"[{};]", code[match.end():], maxsplit=1)[0]
        required = (*REQUIRED, "Errors") if RESULT.search(signature) else REQUIRED
        found = sections(preceding_docs(source, code, start))
        missing = [f"# {name}" for name in required if name not in found]
        if missing:
            line = source.count("\n", 0, start) + 1
            faults.append(f"{label}:{line}: missing {', '.join(missing)}")
    return faults


def self_test() -> list[str]:
    """Check good docs and planted missing sections without writing source files."""
    docs = "/// # Usage\n/// # Examples\n/// # See also\n"
    result = "pub fn example<T>() -> core::result::Result<T, Error> { Ok(1) }\n"
    good = docs + "/// # Errors\n#[must_use]\n" + result
    cases = [("complete", good, []), ("plain", docs + "pub fn x() {}", [])]
    for heading in (*REQUIRED, "Errors"):
        cases.append((heading, good.replace(f"/// # {heading}\n", ""), [f"# {heading}"]))
    cases += [
        ("bare", "pub fn x() {}", ["# Usage", "# Examples", "# See also"]),
        ("const", "pub const fn x() -> bool { true }", ["# Usage"]),
        ("private", "fn x() {}\npub(crate) fn y() {}", []),
        ("comments", '// pub fn x() {}\n/* nested /* inner */ pub fn y() {} */', []),
        ("literal", 'const X: &str = r##"pub fn x() {}"##;', []),
        ("fenced", "/// ```\n" + docs + "/// ```\npub fn x() {}", ["# Usage"]),
        ("unattached", docs + "struct X;\npub fn x() {}", ["# Usage"]),
        ("attributes", docs + '#[cfg(\n feature = "std"\n)]\npub fn x() {}', []),
        ("multiline", docs + "pub\nasync fn x()\n -> Result<(), Error> {}", ["# Errors"]),
    ]
    faults = []
    for name, source, missing in cases:
        actual = check_source(source, "sample.rs")
        if bool(actual) != bool(missing) or any(s not in " ".join(actual) for s in missing):
            faults.append(f"self-test {name}: unexpected diagnostics {actual}")
    if check_source("pub fn x() {}", "sample.rs") != [
        "sample.rs:1: missing # Usage, # Examples, # See also",
    ]:
        faults.append("self-test: diagnostic must include the file and declaration line")
    return faults


def main() -> None:
    """Check the crate, or exercise the scanner with --self-test."""
    root = pathlib.Path(__file__).resolve().parents[2]
    if sys.argv[1:] == ["--self-test"]:
        faults = self_test()
    elif sys.argv[1:]:
        sys.exit("usage: check_fn_docs.py [--self-test]")
    else:
        faults = []
        for path in sorted((root / "src").rglob("*.rs")):
            faults.extend(check_source(path.read_text(encoding="utf-8"), str(path.relative_to(root))))
    for fault in faults:
        print(fault, file=sys.stderr)
    if faults:
        sys.exit(1)
    print("check_fn_docs: public function sections ok")


if __name__ == "__main__":
    main()
