"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import functools
import os
import re
import shlex
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (r"XLL|Excel XLL", ("excel-xll/", "xll/"), ("excel-xll", "excel_xll", "xll")),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!JavaScript)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/")
NEUTRAL_FILES = {"AGENTS.md", "README.md", "CHANGELOG.md"}
GLOBAL_STEPS = {
    "Python lint v1",
    "JavaScript lint v1",
    "Python package version equals the crate version",
}
# Binding steps shared by the foreign-language gates, rather than repository checks.
SHARED_BINDING = re.compile(r"C library:|Basics:.*C library")
STEP = re.compile(r'^step "([^"]*)"')
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name == "docs/c-api.md" or name.startswith("tests/"):
        return "capi" if name == "docs/c-api.md" else "rust"
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|tools/gen_{stem}\.\w+)"
            if re.fullmatch(own, name):
                return lang
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        # Consume compound names first, so excel-xll does not also name Excel.
        support = name
        for compound in ("excel-xll", "excel_xll"):
            support = support.replace(compound, "xll")
        found = {
            lang
            for lang, (_, _, stems) in LANGUAGES.items()
            for stem in stems
            if re.search(rf"(?:^|[._/-]){re.escape(stem)}(?:[._/-]|$)", support)
        }
        return found.pop() if len(found) == 1 else None
    if (
        name in NEUTRAL_FILES
        or name.startswith(NEUTRAL)
        or (name.startswith("docs/") and Path(name).suffix in {".md", ".txt", ".rst"})
    ):
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    # Include consumers of a changed binding, then include the prerequisites of that set.
    for _ in NEEDS:
        langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title in GLOBAL_STEPS:
        return None
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


@functools.cache
def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (
            language(title) not in {None, *langs}
            or ("rust" not in langs and CORE.match(title))
            or (not langs - {"rust"} and SHARED_BINDING.match(title))
        )
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # Keep shared setup/build steps used later. Language dependencies are explicit in NEEDS;
    # incidental variable names or reused output folders must not retain unrelated bindings.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if (
            i in out
            and language(parts[i][0]) is None
            and not SHARED_BINDING.match(parts[i][0])
            and (shared or any(uses(later, name) for name in names(body)))
        ):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    paths = [p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "tools/gate.d").glob("*.sh"))]
    short = short.replace("for part in tools/gate.d/[0-9][0-9]-*.sh; do", part_loop(paths, langs))
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


def part_loop(paths: list[str], langs: set[str]) -> str:
    """Keep shared gate parts and the parts of the selected languages."""
    selected = [
        shlex.quote(path)
        for path in paths
        if re.fullmatch(r"tools/gate\.d/[0-9][0-9]-.+\.sh", path)
        and owner(path) in {None, "", *langs}
    ]
    return f"for part in {' '.join(selected)}; do"


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT, stdin=pipe, stdout=pipe, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def step_errors(parts: list[tuple[str, str]], langs: set[str], left_out: list[str]) -> list[str]:
    """Check that scoping preserves prerequisites and checks, and omits unrelated bindings."""
    errors = []
    for title, _ in parts:
        own = language(title)
        if own in langs and title in left_out:
            errors.append(f"a required language step is left out: {title}")
        if own and own not in langs and title not in left_out:
            errors.append(f"an unrelated language step remains: {title}")
        if (
            own is None
            and not CORE.match(title)
            and not SHARED_BINDING.match(title)
            and title in left_out
        ):
            errors.append(f"a repository check is left out: {title}")
        if langs == {"rust"} and SHARED_BINDING.match(title) and title not in left_out:
            errors.append(f"a C binding step remains: {title}")
        if "rust" in langs and CORE.match(title) and title in left_out:
            errors.append(f"a Rust step is left out: {title}")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    # Given each changed path set, when classified, then only its affected languages remain.
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            (["AGENTS.md", "README.md", "docs/guide.md"], set()),
            (["tests/stair.rs"], {"rust"}),
            (["capi/src/lib.rs"], None),
            (["unknown.file"], None),
            (["docs/unknown.rs"], None),
            (["tools/language_gaps/unknown.txt"], None),
            (["tools/gate.d/64-php-go.sh"], None),
            (["tools/gate.d/64-graph.sh"], None),
            (["tools/gate.d/64-shared.sh"], None),
            (["tools/gate.d/64-php.sh"], {"php"}),
            (["tools/language_gaps/php.txt"], {"php"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/lint/ruff.toml"], None),
            (["php/a.php", "docs/guide.md"], {"php"}),
            (["docs/php.md"], {"php"}),
            (["docs/c-api.md"], {"capi"}),
            (["excel/a.ts"], {"excel", "wasm", "xll"}),
            (["kotlin/a.kt"], {"kotlin", "java"}),
            (["vb/a.vb"], {"vb", "csharp"}),
            (["wasm/js/api.js"], {"wasm", "excel", "sheets", "xll"}),
            (["tests/stair.rs", "php/a.php"], {"rust", "php"}),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    for lang, (_, folders, stems) in LANGUAGES.items():
        errors.extend(
            f"{name}: wrong owner"
            for name in (
                f"{folders[0]}example",
                f"tools/gate.d/10-{stems[0]}.sh",
                f"tools/language_gaps/{stems[0]}.txt",
                f"tools/lint/{stems[0]}_rules.toml",
            )
            if owner(name) != lang
        )
    paths = ["tools/gate.d/10-php.sh", "tools/gate.d/20-go.sh", "tools/gate.d/30-shared.sh"]
    if part_loop(paths, {"php"}) != (
        "for part in tools/gate.d/10-php.sh tools/gate.d/30-shared.sh; do"
    ):
        errors.append("gate parts: other languages must be left out and shared checks must stay")
    # Given the real gate, when scoped, then required steps and repository checks remain,
    # unrelated bindings disappear, and the resulting shell script is valid.
    parts = sections(text)
    for lang in (*LANGUAGES, "rust", "capi", ""):
        langs = kept([f"{lang}/example"]) if lang in LANGUAGES else {lang} - {""}
        assert langs is not None, f"{lang}: a known language requires the whole gate"
        short, left_out = shorten(text, langs)
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        errors.extend(f"{lang}: {error}" for error in step_errors(parts, langs, left_out))
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
