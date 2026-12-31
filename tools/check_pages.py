"""Check user pages against the Rust API and shared plain-language paragraphs."""

import re
import sys
from html import unescape
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-arch-geom/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join((
    f"[Rust]({BASE}README.md)",
    f"[Go]({BASE}go/README.md)",
    f"[Python]({BASE}python/README.md)",
    f"[JavaScript and TypeScript]({BASE}wasm/js/README.md)",
    f"[C]({BASE}docs/c-api.md)",
    f"[R]({BASE}r/README.md)",
    f"[Perl]({BASE}docs/perl.md)",
    f"[Java]({BASE}java/README.md)",
    f"[Ada]({BASE}docs/ada.md)",
    f"[Kotlin]({BASE}kotlin/README.md)",
    f"[Fortran]({BASE}fortran/README.md)",
    f"[MATLAB and Octave]({BASE}docs/matlab.md)",
    f"[C# and .NET]({BASE}csharp/README.md)",
    f"[Excel]({BASE}docs/excel.md)",
    f"[PHP]({BASE}php/README.md)",
    f"[Swift]({BASE}swift/README.md)",
    f"[Visual Basic]({BASE}vb/README.md)",
    f"[COBOL]({BASE}cobol/README.md)",
))
FOOTER = ("---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->")
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)
LANGUAGE_PAGES = {"docs/ada.md": "Ada", "wasm/js/README.md": "JavaScript",
                  "csharp/README.md": "C#", "fortran/README.md": "Fortran"}
PREPARING = "<!-- package: in preparation -->"
NEW_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
HEADERS = re.compile(r"^### +`?([\w:]+)`?(?:\(\))? *$", re.MULTILINE)


def normalize(name: str) -> str:
    """Match snake case, camel case and Go constructors."""
    return re.sub(r"^new", "", name.replace("_", "").lower())


def sections(text: str) -> list[tuple[str, str]]:
    """Read named function sections, ending at the next section heading."""
    return [(m[1], re.split(r"^#{1,3} +", text[m.end():], maxsplit=1,
                           flags=re.MULTILINE)[0]) for m in HEADERS.finditer(text)]


def paragraphs(text: str) -> dict[str, str]:
    """Read the exact first paragraph after each plain-words label."""
    result = {}
    for name, block in sections(text):
        match = re.search(r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n].*?)(?=\n\s*\n|$)",
                          block, re.DOTALL)
        paragraph = match[1].strip() if match else ""
        result[normalize(name)] = "" if paragraph.startswith(("**", "#")) else paragraph
    return result


def public_functions(root: Path) -> set[str]:
    """Read public modules and methods, including the root-exported Float trait."""
    lib = (root / "src/lib.rs").read_text()
    names = set(re.findall(r"^pub (?:const )?fn (\w+)", lib, re.MULTILINE))
    for module in re.findall(r"pub mod (\w+);", lib):
        source = (root / f"src/{module}.rs").read_text()
        names.update(re.findall(r"^pub (?:const )?fn (\w+)", source, re.MULTILINE))
        for owner, body in re.findall(r"impl (\w+) \{(.*?)^}", source, re.DOTALL | re.MULTILINE):
            names.update(f"{owner}::{name}"
                         for name in re.findall(r"pub (?:const )?fn (\w+)", body))
    source = (root / "src/float.rs").read_text().split("fn f64_to_f32", 1)[0]
    names.update("Float::" + name for name in re.findall(r"^    fn (\w+)", source, re.MULTILINE))
    return names


def check_catalog(path: str, text: str, names: set[str]) -> list[str]:
    """Require one complete section for each public function or callable method."""
    blocks = sections(text)
    errors = []
    for name in sorted(names):
        base = re.sub(r"_(?:u|u_f32|propagate)$", "", name)
        if base != name and base in names:
            plain = [block for header, block in blocks if header == base]
            if len(plain) == 1 and f"`{name}`" not in plain[0]:
                errors.append(f"{path}: {name}: not named in the section of {base}")
            elif len(plain) != 1:
                errors.append(f"{path}: {name}: needs exactly one function section")
            continue
        found = [block for header, block in blocks if header == name]
        if len(found) != 1:
            errors.append(f"{path}: {name}: needs exactly one function section")
        elif not paragraphs(f"### {name}\n{found[0]}").get(normalize(name)):
            errors.append(f"{path}: {name}: missing plain words")
        else:
            errors.extend(f"{path}: {name}: missing {label}"
                          for label in ("Inputs", "Result", "It fails when", "Method")
                          if not re.search(rf"\*\*{label}:\*\*\s*\S", found[0]))
    return errors


def check_page(path: str, text: str, catalog: dict[str, str]) -> list[str]:
    """Validate marked pages and name each broken contract."""
    if "<!-- user-page -->" not in text.splitlines():
        return []
    errors = []
    for value, fault in ((LANGUAGES, "Languages line"), (FOOTER, "footer")):
        if value not in text:
            errors.append(f"{path}: missing {fault}")
    shared = Path(path).name in ("functions.md", "under-construction.md")
    if not shared and "## Release notes" not in text.splitlines():
        errors.append(f"{path}: missing Release notes")
    body, separator, technical = text.partition("\n## Technical notes\n")
    if separator and re.search(r"^#{1,2} +", technical, re.MULTILINE):
        errors.append(f"{path}: Technical notes must be the last section")
    errors.extend(f"{path}: banned text: {banned}" for banned in BANNED
                  if banned.lower() in body.lower())
    if "<!-- user-page -->" in body:
        errors.extend(check_registry_text(path, body))
    if Path(path).name == "under-construction.md":
        return errors
    if path in NEW_PAGES and PREPARING in text.splitlines():
        return errors
    return errors + check_functions(path, body, catalog)


def check_registry_text(path: str, text: str) -> list[str]:
    """Reject user-page claims that a package is absent from a registry."""
    prose = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("|"))
    return [f"{path}: package absence claim: {match.group(0)}"
            for match in REGISTRY_ABSENCE.finditer(prose)]


def check_functions(path: str, body: str, catalog: dict[str, str]) -> list[str]:
    """Check function coverage and exact wording, allowing explicit omissions."""
    errors = []
    lines = re.findall(r"^Not in this language: (.+)$", body, re.MULTILINE)
    omitted = {normalize(name) for line in lines
               for name in re.findall(r"[\w:]+", line)}
    actual = paragraphs(body)
    for header, block in sections(body):
        name = normalize(header)
        if name in catalog and paragraphs(f"### {header}\n{block}")[name] != catalog[name]:
            errors.append(f"{path}: {name}: changed or missing plain words")
    errors.extend(f"{path}: missing function {name}" for name in catalog
                  if name not in actual and name not in omitted)
    errors.extend(f"{path}: unknown omitted function {name}" for name in omitted - catalog.keys())
    return errors


def catalog_for_page(reference: str, path: str) -> dict[str, str]:
    """Keep Rust-only APIs in Rust pages without claiming other language bindings exist."""
    catalog = paragraphs(reference)
    if path in ("README.md", "docs/pages/functions.md"):
        return catalog
    language = LANGUAGE_PAGES.get(path) or ("Go" if path.startswith("go/") else "")
    unavailable = set()
    for name, block in sections(reference):
        availability = re.search(r"\*\*Availability:\*\* ([^\n]+)", block)
        if availability and (not language or language not in availability[1]):
            unavailable.add(normalize(name))
    return {name: paragraph for name, paragraph in catalog.items() if name not in unavailable}


def check_explanations(path: str, text: str) -> list[str]:
    """Require ordered explanations, short paragraphs and valid related-call links."""
    blocks = sections(text)
    anchors = {name.lower().replace(":", "") for name, _ in blocks}
    errors = []
    for name, block in blocks:
        labels = re.findall(r"\*\*([^*\n]+):\*\*", block)
        if labels[:3] != ["In plain words", "More detail", "How it fits"]:
            errors.append(f"{path}: {name}: order must be In plain words, More detail, How it fits")
        for label, minimum, maximum in (("More detail", 2, 6), ("How it fits", 1, 3)):
            matches = re.findall(rf"\*\*{label}:\*\* ([^\n]+)", block)
            if len(matches) != 1:
                errors.append(f"{path}: {name}: needs exactly one {label} paragraph")
                continue
            paragraph = matches[0]
            plain = re.sub(r"`[^`]+`|<[^>]+>|\[[^]]+\]\(\S+\)", "term", paragraph)
            count = len([s for s in re.split(r"[.!?](?:\s+|$)", plain) if s.strip()])
            if not minimum <= count <= maximum:
                errors.append(f"{path}: {name}: {label} needs {minimum} to {maximum} sentences")
            if label == "More detail":
                if not re.search(r"\]\(https://en\.wikipedia\.org/wiki/\S+\)", paragraph):
                    errors.append(f"{path}: {name}: More detail needs a Wikipedia method link")
            else:
                links = re.findall(r"\]\(#([^)]*)\)", paragraph)
                if any(link not in anchors for link in links):
                    errors.append(f"{path}: {name}: invalid function link in How it fits")
                own = name.lower().replace(":", "")
                if len(anchors) > 1 and not any(link in anchors - {own} for link in links):
                    errors.append(f"{path}: {name}: How it fits needs another function link")
    return errors


def check_glossary(path: str, text: str) -> list[str]:
    """Require glossary hover definitions and define terms at their first prose use."""
    errors = []
    glossary = re.search(r"^## Words to know\n(.*?)(?=^## |\Z)", text, re.DOTALL | re.MULTILINE)
    if not glossary:
        return [f"{path}: missing Words to know"]
    abbr = r'<abbr title="([^"<>]+)">([^<>]+)</abbr>'
    if text.count("<abbr") != len(re.findall(abbr, text)):
        errors.append(f"{path}: malformed hover definition")
    terms = {label for _, label in re.findall(abbr, glossary[1])}
    errors.extend(f"{path}: glossary link needs a hover definition: {label}"
                  for label in re.findall(
                      r"\[([^]]+)\]\(https://en\.wikipedia\.org/wiki/\S+\)", glossary[1])
                  if not re.fullmatch(abbr, label))
    introduction = text[:glossary.start()]
    introduction = re.sub(r"^\*\*Languages:\*\*[^\n]*", "", introduction, flags=re.MULTILINE)
    prose = re.sub(r"```.*?```|`[^`]*`|^#+[^\n]*", "", introduction, flags=re.DOTALL | re.MULTILINE)
    prose = re.sub(abbr, lambda m: "\0" + m[2] + "\0", prose)
    prose = re.sub(r"\[([^]]+)\]\(\S+\)", r"\1", prose)
    for term in sorted(terms):
        first = re.search(r"(?<![\w-])" + re.escape(term) + r"(?![\w-])", prose, re.IGNORECASE)
        if first and (first.start() == 0 or prose[first.start() - 1] != "\0"
                      or prose[first.end():first.end() + 1] != "\0"):
            errors.append(f"{path}: first use needs a hover definition: {unescape(term)}")
    return errors


def glossary_self_test() -> None:
    """Given glossary text, when its rules break, then name the fault."""
    glossary = ('## Words to know\n\n- A [<abbr title="A corner point.">vertex</abbr>]'
                '(https://en.wikipedia.org/wiki/Vertex_(geometry)) is a corner.\n')
    assert not check_glossary("functions.md", glossary)
    assert check_glossary("functions.md", "A vertex.\n\n" + glossary)
    assert not check_glossary("functions.md", "`vertex`\n\n" + glossary)
    assert check_glossary("functions.md", glossary.replace('title="A corner point."', 'title=""'))
    assert check_glossary("functions.md", glossary.replace(
        '<abbr title="A corner point.">vertex</abbr>', "vertex"))
    assert check_glossary("functions.md", "")


FENCE_OPEN = re.compile(r"```[^\s`]*")


def check_fences(path: str, text: str) -> list[str]:
    """Require each code block to open and close on its own line, and not end open."""
    errors = []
    opened = None
    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if opened is None:
            if "```" not in line:
                continue
            if FENCE_OPEN.fullmatch(stripped):
                opened = number
            else:
                errors.append(f"{path}:{number}: fence is not on a line of its own")
        elif "```" in line:
            if stripped == "```":
                opened = None
            elif FENCE_OPEN.fullmatch(stripped):
                errors.append(f"{path}:{number}: fence opens inside an open block")
            else:
                errors.append(f"{path}:{number}: closing fence has text after it")
    if opened is not None:
        errors.append(f"{path}:{opened}: page ends in an open block")
    return errors


def fence_self_test() -> None:
    """Given pages with code blocks, when a fence breaks, then name the fault."""
    good = "Text.\n\n```matlab\nx = 1;\n```\n\nMore text.\n"
    assert not check_fences("good.md", good)
    assert not check_fences("good.md", "```\n```\n")
    bad_close = good.replace("x = 1;\n```", "x = 1;```")
    errors = check_fences("bad.md", bad_close)
    assert any("closing fence has text" in error for error in errors), errors
    bad_open = "```matlab\nx = 1;\n```matlab\ny = 2;\n```\n"
    errors = check_fences("bad.md", bad_open)
    assert any("opens inside an open block" in error for error in errors), errors
    bad_end = good + "\n```matlab\nx = 1;\n"
    errors = check_fences("bad.md", bad_end)
    assert any("ends in an open block" in error for error in errors), errors


def registry_self_test() -> None:
    """Given registry text, when a page claims absence, then name the page."""
    errors = check_registry_text("sample.md", "The package is not on NuGet yet.")
    assert errors, errors
    assert "sample.md" in errors[0], errors
    assert "not on NuGet" in errors[0], errors
    assert not check_registry_text("sample.md", "Use the package from NuGet.")


def section_self_test(page: str, reference: str, catalog: dict[str, str]) -> None:
    """Given changed section text, when checked, then report the page fault."""
    assert check_page("sample.md", page + "\n" + reference.replace("Finds", "Changes"), catalog)
    assert check_page("sample.md", page.replace("Finds", "Changes") + "\n" + reference, catalog)


def self_test() -> None:
    """Given valid pages, when one rule breaks, then name the page and fault."""
    reference = ("### rafter_length\n\n**In plain words:** Finds the cut length.\n\n"
                 "**Inputs:** run (L), positive.\n\n**Result:** length.\n\n"
                 "**It fails when:** run is invalid.\n\n**Method:** geometry.\n")
    catalog = paragraphs(reference)
    page = LANGUAGES + "\n## Release notes\n" + reference + "\n" + FOOTER
    assert not check_page("sample.md", page, catalog)
    cases = [
        (page.replace(reference, ""), "missing function"),
        (page.replace("Finds the cut length.", "Changed words."), "plain words"),
        (page.replace(FOOTER, "<!-- user-page -->"), "footer"),
        (page.replace(LANGUAGES, ""), "Languages"),
        (page.replace("## Release notes", "## History"), "Release notes"),
        (page.replace(reference, "### rafter_length\n"), "plain words"),
    ]
    cases.extend((page + "\n" + text, "banned text") for text in BANNED)
    for broken, fault in cases:
        errors = check_page("sample.md", broken, catalog)
        assert any("sample.md" in error and fault in error for error in errors), errors
    registry_self_test()
    section_self_test(page, reference, catalog)
    assert not check_page("sample.md", page + "\n## Technical notes\nfixture", catalog)
    assert check_page("sample.md", page + "\n## Technical notes\nfixture\n## More", catalog)
    assert not check_page("sample.md", page.replace("rafter_length", "NewRafterLength"), catalog)
    assert not check_page("sample.md", page.replace("rafter_length", "rafterLength"), catalog)
    omitted = page.replace(reference, "Not in this language: rafter_length")
    assert not check_page("sample.md", omitted, catalog)
    assert check_page("sample.md", page.replace(reference, "Not in this language: other"), catalog)
    assert not check_catalog("functions.md", reference, {"rafter_length"})
    assert check_catalog("functions.md", reference, {"rafter_length", "pitch_angle"})
    assert check_catalog("functions.md", reference * 2, {"rafter_length"})
    for label in ("Inputs", "Result", "It fails when", "Method"):
        assert check_catalog("functions.md", reference.replace(label, "Removed"), {"rafter_length"})
    rust_reference = reference + "\n**Availability:** Rust only.\n"
    assert catalog_for_page(rust_reference, "README.md") == catalog
    assert catalog_for_page(rust_reference, "docs/pages/functions.md") == catalog
    assert not catalog_for_page(rust_reference, "go/README.md")
    assert catalog_for_page(reference, "go/README.md") == catalog
    native_reference = reference + "\n**Availability:** Rust, Go and Ada.\n"
    assert catalog_for_page(native_reference, "go/README.md") == catalog
    assert catalog_for_page(native_reference, "docs/ada.md") == catalog
    assert not catalog_for_page(native_reference, "docs/excel.md")
    # Given a function that the page language has, then the page needs its section.
    for page_path, name in (("wasm/js/README.md", "JavaScript"), ("csharp/README.md", "C#"),
                            ("fortran/README.md", "Fortran")):
        listed = reference + f"\n**Availability:** Rust and {name}.\n"
        assert catalog_for_page(listed, page_path) == catalog
        assert not catalog_for_page(listed, "go/README.md")
        other = reference + "\n**Availability:** Rust and Ada.\n"
        assert not catalog_for_page(other, page_path)
    assert check_catalog("functions.md", "", {"rafter_length"})
    assert not check_page("sample.md", "unmarked page", catalog)
    # Given a new language page, then the marker line decides if functions are checked.
    stub = LANGUAGES + "\n" + PREPARING + "\n## Release notes\nNo release yet.\n" + FOOTER
    assert not check_page("kotlin/README.md", stub, catalog)
    assert check_page("kotlin/README.md", stub.replace(PREPARING, ""), catalog)
    assert check_page("kotlin/README.md", stub.replace(FOOTER, "<!-- user-page -->"), catalog)
    # Given two related calls, when their explanations break, then identify the fault.
    explained = reference.replace(
        "**Inputs:**",
        "**More detail:** Returns a length. Uses the "
        "[Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).\n\n"
        "**How it fits:** Use [slope_factor](#slope_factor) first.\n\n**Inputs:**")
    explained += explained.replace("rafter_length", "slope_factor").replace(
        "[slope_factor](#slope_factor)", "[rafter_length](#rafter_length)")
    assert not check_explanations("functions.md", explained)
    for before, after, fault in (
        ("**More detail:**", "**Details:**", "More detail"),
        ("**How it fits:**", "**Related:**", "How it fits"),
        ("Returns a length. Uses the", "Uses the", "2 to 6 sentences"),
        ("https://en.wikipedia.org/wiki/", "https://example.org/", "Wikipedia"),
        ("#slope_factor", "#missing", "function link"),
        ("#slope_factor", "#rafter_length", "other function"),
    ):
        errors = check_explanations("functions.md", explained.replace(before, after))
        assert any(fault in error for error in errors), errors
    glossary_self_test()
    fence_self_test()
    print("check_pages self-test: OK")


def main() -> int:
    """Run the self-test or check the repository pages."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        sys.exit("usage: check_pages.py [--self-test]")
    root = Path(__file__).resolve().parent.parent
    reference = root / "docs/pages/functions.md"
    text = reference.read_text()
    errors = check_catalog(str(reference.relative_to(root)), text, public_functions(root))
    errors.extend(check_explanations(str(reference.relative_to(root)), text))
    errors.extend(check_glossary(str(reference.relative_to(root)), text))
    for path in sorted(root.rglob("*.md")):
        if path.relative_to(root).parts[0] in ("target", "vendor", ".git", "node_modules"):
            continue
        errors.extend(check_fences(str(path.relative_to(root)), path.read_text()))
    paths = [root / name for name in
             ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
              "fortran/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
              *NEW_PAGES)]
    paths.extend(root.glob("docs/*.md"))
    paths.extend(root.glob("docs/pages/*.md"))
    for path in paths:
        relative = str(path.relative_to(root))
        errors.extend(check_page(relative, path.read_text(), catalog_for_page(text, relative)))
    print("\n".join(errors) if errors else "check_pages: OK")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
