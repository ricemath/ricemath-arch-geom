"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists one missing function per line for that language.
Each list only becomes shorter: --write changes only lists that shrink, deleting empty files.
When the folder does not exist, --write creates it from the missing functions.
--exports compares the header with the names in the compiled C library.
"""

import asyncio
import os
import re
import shutil
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    # The number forms of this language come with their own task.
    bases = {
        n: n.removesuffix(ending)
        for n in all_names
        for ending in ("_ratio", "_i64")
        if n.endswith(ending) and n.removesuffix(ending) in all_names
    }
    return {
        (x, n)
        for x, there in have.items()
        for n in all_names
        if not spellings(n) & there and not (n in bases and spellings(bases[n]) & there)
    }


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read separate language lists, rejecting legacy and unknown gap files."""
    legacy = path.with_suffix(".txt")
    if legacy.exists():
        msg = (
            "tools/language_gaps.txt is obsolete: take the version of the base "
            "(when the base has no file, git rm tools/language_gaps.txt), "
            "then run python3 -I tools/check_language_functions.py --write"
        )
        raise ValueError(msg)
    found: set[tuple[str, str]] = set()
    if not path.exists():
        return found
    for file in sorted(path.iterdir()):
        if file.suffix != ".txt" or file.stem not in LANGUAGES or not file.is_file():
            msg = f"{file.name}: unknown language gap file"
            raise ValueError(msg)
        for line in file.read_text(encoding="utf-8").splitlines():
            name = line.strip()
            if not name or name.startswith("#"):
                continue
            if not WORD.fullmatch(name):
                msg = f"{file.name}: invalid function name: {name}"
                raise ValueError(msg)
            found.add((file.stem, name))
    return found


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Create initial lists or shrink existing ones, leaving unchanged files untouched."""
    before = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= before
    path.mkdir(parents=True, exist_ok=True)
    for language in LANGUAGES:
        old = {n for x, n in before if x == language}
        new = {n for x, n in now if x == language}
        file = path / f"{language}.txt"
        if not new:
            file.unlink(missing_ok=True)
        elif old != new:
            file.write_text(GAP_HEADER + "".join(n + "\n" for n in sorted(new)), encoding="utf-8")


def gap_storage_test() -> None:
    """Given shared gaps, when one language finishes, then only its file changes."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "tools/language_gaps"
        original = {("go", "alpha"), ("go", "beta"), ("java", "alpha")}
        write_gaps(path, original, [])
        assert read_gaps(path) == original
        assert {p.name for p in path.iterdir()} == {"go.txt", "java.txt"}
        go, java = path / "go.txt", path / "java.txt"
        assert go.read_text(encoding="utf-8").splitlines()[1:] == ["alpha", "beta"]
        before = java.read_bytes(), java.stat().st_mtime_ns
        lost = original - {("go", "alpha")}
        assert "go: alpha is there: run --write" in check(lost, [], read_gaps(path))
        write_gaps(path, lost, [])
        assert (java.read_bytes(), java.stat().st_mtime_ns) == before
        assert read_gaps(path) == lost
        write_gaps(path, original | {("python", "new")}, [])
        assert read_gaps(path) == lost  # Existing lists never grow, even for absent files.
        write_gaps(path, lost - {("go", "beta")}, [])
        assert not go.exists()
        assert (java.read_bytes(), java.stat().st_mtime_ns) == before
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        write_gaps(path, original, [])
        assert not list(path.iterdir())


def gap_source_test() -> None:
    """Given source files, when a function appears, then only that language loses its gap."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        header = root / "capi/include/demo.h"
        header.parent.mkdir(parents=True)
        header.write_text("void rm_demo_alpha(void);\nvoid rm_demo_beta(void);\n", encoding="utf-8")
        sources = {"go": "api.go", "java": "Api.java"}
        for language, filename in sources.items():
            (root / language).mkdir()
            (root / language / filename).write_text("beta", encoding="utf-8")
        all_names = functions(root)
        assert all_names == ["alpha", "beta"]
        lost = absent(all_names, {x: names(root, x) for x in sources})
        assert lost == {("go", "alpha"), ("java", "alpha")}
        path = root / GAPS
        write_gaps(path, lost, [])
        other = path / "java.txt"
        before = other.read_bytes(), other.stat().st_mtime_ns
        (root / "go/api.go").write_text("alpha beta", encoding="utf-8")
        lost = absent(all_names, {x: names(root, x) for x in sources})
        assert check(lost, [], read_gaps(path)) == ["go: alpha is there: run --write"]
        write_gaps(path, lost, [])
        assert not (path / "go.txt").exists()
        assert (other.read_bytes(), other.stat().st_mtime_ns) == before
        assert not check(lost, [], read_gaps(path))
        write_gaps(path, lost, [("java", "alpha", "No compatible representation")])
        assert not other.exists()


def gap_format_test() -> None:
    """Given invalid files, when gaps are read or written, then both operations reject them."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "language_gaps"
        path.mkdir()
        for filename, content in (
            ("unknown.txt", "alpha\n"),
            ("go.csv", "alpha\n"),
            ("go.txt", "alpha: java\n"),
            ("../language_gaps.txt", "alpha: go\n"),
        ):
            bad = path / filename
            bad.write_text(content, encoding="utf-8")
            for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
                message = ""
                try:
                    operation()
                except ValueError as error:
                    message = str(error)
                assert bad.name in message, f"accepted invalid gap file: {bad.name}"
                if bad.name == "language_gaps.txt":
                    assert "git rm tools/language_gaps.txt" in message
                    assert "python3 -I tools/check_language_functions.py --write" in message
            bad.unlink()


async def gap_git(root: Path, *args: str) -> None:
    """Run Git only in the temporary merge-test repository, with a bounded duration."""
    pipe = asyncio.subprocess.PIPE
    task = await asyncio.create_subprocess_exec(
        "git",
        "-C",
        str(root),
        *args,
        stdout=pipe,
        stderr=pipe,
        env={
            **{k: v for k, v in os.environ.items() if not k.startswith("GIT_")},
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
        },
    )
    try:
        out, err = await asyncio.wait_for(task.communicate(), timeout=10)
    except TimeoutError:
        task.kill()
        await task.communicate()
        raise
    assert task.returncode == 0, (args, out.decode(), err.decode())


async def gap_merge_test() -> None:
    """Given two languages, when both remove a shared function, then Git merges cleanly."""
    if shutil.which("git") is None:
        print("language gap merge self-test: skipped (git absent)")
        return
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        path = root / "tools/language_gaps"
        original = {(x, n) for x in ("go", "java") for n in ("alpha", "beta")}
        write_gaps(path, original, [])
        await gap_git(root, "init", "--initial-branch=baseline")
        await gap_git(root, "config", "user.name", "Gap test")
        await gap_git(root, "config", "user.email", "gap@example.invalid")
        await gap_git(root, "config", "commit.gpgsign", "false")
        await gap_git(root, "add", ".")
        await gap_git(root, "commit", "-m", "Initial gaps")
        for language in ("go", "java"):
            await gap_git(root, "checkout", "-b", language, "baseline")
            write_gaps(path, original - {(language, "alpha")}, [])
            await gap_git(root, "add", ".")
            await gap_git(root, "commit", "-m", "Remove completed function")
        await gap_git(root, "merge", "--no-edit", "go")
        assert read_gaps(path) == {(x, "beta") for x in ("go", "java")}


def number_forms_test() -> None:
    """Given C forms, defer only those whose plain function exists in the language."""
    forms = ["alpha", "alpha_ratio", "alpha_i64"]
    assert absent(forms, {"go": {"alpha"}}) == set()
    assert absent(forms, {"go": set()}) == {("go", n) for n in forms}
    for form in forms[1:]:
        assert absent([form], {"go": {"alpha"}}) == {("go", form)}
    assert absent([*forms, "beta"], {"go": {"alpha"}}) == {("go", "beta")}
    assert absent(["alpha", "alpha_f32"], {"go": {"alpha"}}) == {("go", "alpha_f32")}
    assert absent(["alpha_u"], {"go": {"alpha"}}) == {("go", "alpha_u")}
    assert absent(forms, {"go": {"alpha"}, "ada": set()}) == {("ada", n) for n in forms}
    assert check(absent(forms, {"go": {"alpha"}}), [], set()) == []
    assert check(absent(["alpha_ratio"], {"go": {"alpha"}}), [], set()) == [
        "go: alpha_ratio is absent"
    ]


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    number_forms_test()
    gap_storage_test()
    gap_source_test()
    gap_format_test()
    asyncio.run(gap_merge_test())
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_names(data: bytes) -> set[str]:
    """Return the defined dynamic symbols of a 64-bit little-endian ELF file."""
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit("the library is not a 64-bit little-endian ELF file")
    start, size, count = (
        int.from_bytes(data[o : o + n], "little") for o, n in ((40, 8), (58, 2), (60, 2))
    )
    sections = [data[start + i * size : start + (i + 1) * size] for i in range(count)]
    found: set[str] = set()
    for head in sections:
        if int.from_bytes(head[4:8], "little") != 11:  # SHT_DYNSYM
            continue
        offset, length = (int.from_bytes(head[o : o + 8], "little") for o in (24, 32))
        text = sections[int.from_bytes(head[40:44], "little")]
        strings = int.from_bytes(text[24:32], "little")
        for at in range(offset, offset + length, 24):
            name, shndx = int.from_bytes(data[at : at + 4], "little"), data[at + 6 : at + 8]
            if shndx != b"\0\0":
                end = data.index(b"\0", strings + name)
                found.add(data[strings + name : end].decode("ascii", errors="replace"))
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {n for n in dynamic_names(Path(library).read_bytes()) if n.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
