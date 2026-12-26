#!/usr/bin/env python3
"""Register of sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail when the register is wrong or a file is stale
python3 -I tools/bibliography.py --write   write works.bib, pages, rustdoc References, README line

Form: see docs/bibliography/README.md.
"""

import argparse
import re
import sys
import tomllib
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

Table = dict[str, Any]
Sections = Callable[[str], str]
Tables = tuple[Table, Table, dict[str, str], dict[str, tuple[str, int]]]

# Modules that the register covers. The list only grows.
COVERED = [
    "arc",
    "batch",
    "framing",
    "pitch",
    "polygon",
    "polygon_clip",
    "polygon_offset",
    "polygon_triangulate",
    "rafter_cuts",
    "ramp",
    "roof",
    "shade",
    "shade_window",
    "stair",
    "stair_headroom",
    "stair_winder",
    "uncertain",
    "volume",
    "whole_task",
]
# In these modules only the listed types count (the other impls are not in this part).
ONLY_TYPES = {"uncertain": {"Measured"}}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
MARK = "/// # References"


def read_text(path: Path) -> str:
    """Return the text of a file, or an empty text."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


def load_toml(path: Path, errors: list[str]) -> Table:
    """Parse a TOML file; add an error when it is not valid."""
    try:
        return tomllib.loads(read_text(path))
    except tomllib.TOMLDecodeError as error:
        errors.append(f"{path}: not valid TOML: {error}")
        return {}


def scan_functions(root: Path, modules: list[str]) -> dict[str, tuple[str, int]]:
    """Return {name: (module, line_index)} for the public functions of the covered modules."""
    found = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        cur = None
        lines = read_text(path).splitlines()
        for i, line in enumerate(lines):
            if line.startswith(("mod tests", "#[cfg(test)]")):
                break
            if line.startswith("}"):
                cur = None
            m = IMPL_RE.match(line)
            if m and " for " not in line:
                cur = m.group(1)
            m = FN_RE.match(line)
            if not m:
                continue
            if cur is not None:
                if module in ONLY_TYPES and cur not in ONLY_TYPES[module]:
                    continue
                name = f"{cur}::{m.group(2)}"
            else:
                name = m.group(2)
            found[name] = (module, i)
    return found


def anchor(heading: str) -> str:
    """Return the anchor of a heading."""
    text = heading.strip().lower()
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


def method_sections(root: Path, module: str) -> dict[str, str]:
    """Return {anchor: section text} of docs/methods/<module>.md."""
    sections = {}
    cur = None
    for line in read_text(root / "docs" / "methods" / f"{module}.md").splitlines():
        if line.startswith("## "):
            cur = anchor(line[3:])
            sections[cur] = ""
        elif cur is not None:
            sections[cur] += line + "\n"
    return sections


def entry_for(functions: Table, name: str) -> Table | None:
    """Return the entry of a function, or the entry of its type."""
    if name in functions:
        return functions[name]
    if "::" in name:
        return functions.get(name.split("::", 1)[0] + "::*")
    return None


def is_complete(
    name: str, functions: Table, sections_of: Sections, seen: tuple[str, ...] = ()
) -> tuple[bool, str]:
    """Return (complete, reason)."""
    entry = entry_for(functions, name)
    if entry is None:
        return False, "no entry"
    kind = entry.get("kind")
    if kind == "same-as":
        base = entry.get("of", "")
        if base in seen:
            return False, "same-as loop"
        ok, _ = is_complete(base, functions, sections_of, (*seen, name))
        return ok, "" if ok else f"same-as `{base}`, which is incomplete"
    if kind in ("definition", "derived"):
        word = "Definition:" if kind == "definition" else "Derivation:"
        if word in sections_of(entry.get("method", "")):
            return True, ""
        return False, f"{kind}: the method section has no '{word}' part"
    return _ref_complete(entry)


def _ref_complete(entry: Table) -> tuple[bool, str]:
    """Return (complete, reason) for an entry that has refs."""
    if any(
        ref.get("locator", "missing") != "missing" and ref.get("read") in ("direct", "via")
        for ref in entry.get("refs", [])
    ):
        return True, ""
    return False, "no ref with a locator that was read"


def read_spec_citations(root: Path) -> Iterator[tuple[str, str, str | None]]:
    """Yield (file, work, read) of the spec citations that have a `work:` key."""
    for path in sorted((root / "spec").glob("*.yaml")):
        work = read = None
        for line in (*read_text(path).splitlines(), "  - source:"):
            if line.strip().startswith("- source:"):
                if work is not None:
                    yield path.name, work, read
                work = read = None
            m = re.match(r"\s+work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip("\"'")
            m = re.match(r"\s+read:\s*(\S+)", line)
            if m:
                read = m.group(1)


def read_gaps(path: Path) -> dict[str, str]:
    """Read the gap list: name, tab, reason."""
    gaps = {}
    for line in read_text(path).splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    return gaps


def load(root: Path) -> tuple[Table, Table, dict[str, str], set[str], list[str]]:
    """Load the register files."""
    errors = []
    b = root / "docs" / "bibliography"
    works = load_toml(b / "works.toml", errors)
    functions = load_toml(b / "functions.toml", errors)
    gaps = read_gaps(root / "docs" / "missing-citations.txt")
    first_text = read_text(b / "first-gaps.txt").splitlines()
    first = {line.split("\t")[0] for line in first_text if line.strip()}
    return works, functions, gaps, first, errors


def check_works(works: Table, errors: list[str]) -> None:
    """Check the fields of each work."""
    for key, work in works.items():
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        errors.extend(
            f"work {key}: write the field '{field}' in works.toml"
            for field in ("authors", "title", "checked")
            if field not in work
        )


def check_refs(name: str, entry: Table, works: Table, errors: list[str]) -> None:
    """Check the refs of one entry."""
    for ref in entry.get("refs", []):
        if ref.get("work") not in works:
            work = ref.get("work")
            errors.append(f"{name}: ref names the work '{work}', which is not in works.toml")
        read = ref.get("read")
        if read not in READS:
            errors.append(f"{name}: ref read must be direct, via or none")
        if ref.get("role") not in ROLES:
            errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in works:
            errors.append(f"{name}: read via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            errors.append(f"{name}: a {read} ref needs a locator that was read")


def check_entry(root: Path, name: str, entry: Table, tables: Tables, errors: list[str]) -> None:
    """Check the kind, the method heading and the name of one entry."""
    _, functions, _, found = tables
    if name.endswith("::*"):
        if not any(n.startswith(name[:-1]) for n in found):
            errors.append(f"{name}: no such type with public methods in src/")
    elif name not in found:
        errors.append(f"{name}: the function does not exist in src/ (remove the entry)")
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in functions and entry.get("of") not in found:
            errors.append(f"{name}: same-as needs `of` = the plain function")
        if entry.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs")
        return
    method = entry.get("method", "")
    path, _, frag = method.partition("#")
    if not method or not frag:
        errors.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
    elif frag not in method_sections(root, Path(path).stem):
        errors.append(f"{name}: the heading '#{frag}' is missing in {path}")


def check_completeness(
    names: set[str], tables: Tables, sections_of: Sections, errors: list[str]
) -> None:
    """Check entries against the gap list."""
    _, functions, gaps, found = tables
    errors.extend(
        f"{name}: public function with no entry; add it to functions.toml "
        "(or the gap list with a reason)"
        for name in sorted(found)
        if entry_for(functions, name) is None and name not in gaps
    )
    for name in sorted(names):
        if name.endswith("::*") or name not in found:
            continue
        ok, why = is_complete(name, functions, sections_of)
        if ok and name in gaps:
            errors.append(f"{name}: complete, remove it from docs/missing-citations.txt")
        if not ok and name not in gaps and entry_for(functions, name) is not None:
            errors.append(
                f"{name}: incomplete ({why}); add it to docs/missing-citations.txt with a reason"
            )


def check_gaps(tables: Tables, first: set[str], errors: list[str]) -> None:
    """Check the gap list."""
    _, functions, gaps, found = tables
    for name, reason in gaps.items():
        if name not in found and name not in functions:
            errors.append(f"{name}: in docs/missing-citations.txt but not in src/")
        if name not in first:
            errors.append(
                f"{name}: in docs/missing-citations.txt but not in first-gaps.txt "
                "(the gap list only gets shorter)"
            )
        if not reason.strip():
            errors.append(f"{name}: write a reason after a tab in docs/missing-citations.txt")


def read_rank(read: object) -> int:
    """Rank a read state."""
    return READS.get(read, 0) if isinstance(read, str) else 0


def check_spec(root: Path, works: Table, functions: Table, errors: list[str]) -> None:
    """Check the spec citations that name a work."""
    for fname, work, read in read_spec_citations(root):
        if work not in works:
            errors.append(
                f"spec/{fname}: citation names the work '{work}', which is not in works.toml"
            )
            continue
        best = max(
            (
                read_rank(r.get("read"))
                for e in functions.values()
                for r in e.get("refs", [])
                if r.get("work") == work
            ),
            default=0,
        )
        if read_rank(read) > best:
            errors.append(f"spec/{fname}: read '{read}' for '{work}' says more than the register")


Register = tuple[list[str], Table, Table, dict[str, str], dict[str, tuple[str, int]]]


def check_register(root: Path, modules: list[str]) -> Register:
    """Run every check; return the errors and the data."""
    works, functions, gaps, first, errors = load(root)
    found = scan_functions(root, modules)
    cache = {}

    def sections_of(method: str) -> str:
        path, _, frag = method.partition("#")
        module = Path(path).stem
        if module not in cache:
            cache[module] = method_sections(root, module)
        return cache[module].get(frag, "")

    check_works(works, errors)
    for name, entry in functions.items():
        check_entry(root, name, entry, (works, functions, gaps, found), errors)
        check_refs(name, entry, works, errors)
    names = set(functions) | set(found) | set(gaps)
    check_completeness(names, (works, functions, gaps, found), sections_of, errors)
    check_gaps((works, functions, gaps, found), first, errors)
    check_spec(root, works, functions, errors)
    return errors, works, functions, gaps, found


def author_text(work: Table) -> str:
    """Join the authors."""
    return " and ".join(work.get("authors", []))


def bib(works: Table) -> str:
    """Return works.bib."""
    out = ["% Generated by tools/bibliography.py --write. Do not edit.\n"]
    for key, w in sorted(works.items()):
        etype = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        out.extend((
            f"@{etype}{{{key},",
            f"  author = {{{author_text(w)}}},",
            f"  title = {{{w['title']}}},",
        ))
        for field in BIB_FIELDS:
            if field in w:
                tag = "journal" if field == "container" and etype == "article" else field
                out.append(f"  {tag} = {{{w[field]}}},")
        out.extend((f"  note = {{checked: {w['checked']}}},", "}\n"))
    return "\n".join(out)


BIB_FIELDS = (
    "year",
    "container",
    "volume",
    "issue",
    "pages",
    "publisher",
    "edition",
    "doi",
    "url",
)
READ_WORDS = {
    "direct": "read directly",
    "via": "taken from another source that was read",
    "none": "nobody read it",
}


def bib_page(works: Table, functions: Table, gaps: dict[str, str]) -> str:
    """Return the bibliography page."""
    out = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit.", ""]
    for key, w in sorted(works.items()):
        out.extend((
            f"## {key}",
            "",
            f"{author_text(w)}. {w['title']}. Kind: {w['kind']}. Checked: {w['checked']}.",
            "",
        ))
        for name in sorted(functions):
            for r in functions[name].get("refs", []):
                if r.get("work") == key:
                    loc = r.get("locator", "missing")
                    word = READ_WORDS[r.get("read", "none")]
                    out.append(f"- `{name}`: locator {loc}, {word}.")
        out.append("")
    out.extend(("## Gaps", ""))
    for name, reason in sorted(gaps.items()):
        out.append(f"- `{name}`: {reason}")
    out.append("")
    return "\n".join(out)


def doc_block(name: str, entry: Table, gaps: dict[str, str], indent: str) -> list[str]:
    """Return the rustdoc References lines of one function."""
    pad = indent + "///"
    lines = [f"{indent}{MARK}", pad]
    if entry.get("kind") == "same-as":
        target = entry["of"]
        lines.append(f"{pad} Same method as `{target}`.")
    else:
        lines.extend((f"{pad} Method: `{entry['method']}`.", pad))
        refs = entry.get("refs", [])
        if refs:
            lines.extend(
                f"{pad} - {r['work']}, {r.get('locator', 'missing')} ({READ_WORDS[r['read']]})."
                for r in refs
            )
        else:
            lines.append(f"{pad} - No source text was read; the method is derived here.")
    if name in gaps:
        lines.extend((pad, f"{pad} Gap: {gaps[name]}."))
    return lines


def rewrite_rust(
    root: Path,
    modules: list[str],
    functions: Table,
    gaps: dict[str, str],
    found: dict[str, tuple[str, int]],
) -> dict[Path, str]:
    """Return {path: new text} of the rust files with the References parts."""
    out = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        lines = read_text(path).splitlines()
        kept = []
        idx = 0
        while idx < len(lines):
            if lines[idx].strip() == MARK:
                # drop the old block: it runs to the end of the doc block
                while idx < len(lines) and lines[idx].lstrip().startswith("///"):
                    idx += 1
                continue
            kept.append(lines[idx])
            idx += 1
        final = []
        for line in kept:
            m = FN_RE.match(line)
            name = m.group(2) if m else None
            if name in functions and found.get(name, (None,))[0] == module:
                j = len(final)
                while j > 0 and final[j - 1].lstrip().startswith("#["):
                    j -= 1
                indent = line[: len(line) - len(line.lstrip())]
                if j > 0 and final[j - 1].lstrip().startswith("///"):
                    final[j:j] = doc_block(name, functions[name], gaps, indent)
            final.append(line)
        text = "\n".join(final) + "\n"
        if text != read_text(path):
            out[path] = text
    return out


def readme_line(functions: Table, gaps: dict[str, str], found: dict[str, tuple[str, int]]) -> str:
    """Return the README line with the counts."""
    plain = [n for n in found if entry_for(functions, n) is not None]
    return (
        f"Sources and methods: {len(plain)} of {len(found)} public functions have a "
        f"register entry; {len(gaps)} are in the gap list "
        "([docs/bibliography/README.md](docs/bibliography/README.md))."
    )


def planned_files(root: Path, modules: list[str]) -> tuple[dict[Path, str], list[str]]:
    """Return the files that --write gives, and the errors."""
    errors, works, functions, gaps, found = check_register(root, modules)
    files = {
        root / "docs" / "bibliography" / "works.bib": bib(works),
        root / "docs" / "pages" / "bibliography.md": bib_page(works, functions, gaps),
    }
    files.update(rewrite_rust(root, modules, functions, gaps, found))
    readme = root / "README.md"
    text = read_text(readme)
    line = "<!-- bibliography -->" + readme_line(functions, gaps, found) + "<!-- /bibliography -->"
    if "<!-- bibliography -->" in text:
        pattern = r"<!-- bibliography -->.*?<!-- /bibliography -->"
        text = re.sub(pattern, lambda _: line, text, flags=re.DOTALL)
    elif text:
        rule = "\n---\n**[justanyone.com]"
        at = text.find(rule)
        if at >= 0:
            text = f"{text[:at].rstrip(chr(10))}\n\n{line}\n{text[at:]}"
        else:
            text = f"{text.rstrip(chr(10))}\n\n{line}\n"
    if text:
        files[readme] = text
    return files, errors


def main() -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--modules", default=",".join(COVERED))
    args = ap.parse_args()
    root = Path(args.root)
    modules = [m for m in args.modules.split(",") if m]
    if args.write:
        files, errors = planned_files(root, modules)
        if errors:
            print("\n".join("bibliography: " + e for e in errors), file=sys.stderr)
            return 1
        for path, text in files.items():
            if read_text(path) != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
                print(f"wrote {path.relative_to(root)}")
        return 0
    files, errors = planned_files(root, modules)
    if not errors:
        for path, text in files.items():
            if read_text(path) != text:
                errors.append(
                    f"{path.relative_to(root)}: differs from what --write gives; "
                    "run tools/bibliography.py --write"
                )
    if errors:
        print("\n".join("bibliography: " + e for e in errors), file=sys.stderr)
        return 1
    print(f"bibliography: ok ({len(files)} written files match)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
