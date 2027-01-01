"""Write the Kotlin wrapper files, the function table of the page and the page examples.

The wrapper is a thin layer over the Java classes. The generator reads the Java sources, the
C headers and docs/pages/functions.md. It uses the standard library only.

Use: gen_kotlin.py [--check | --missing | --examples DIR]
"""

import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/archgeom"
KOTLIN = ROOT / "kotlin/src/main/kotlin/com/ricemath/archgeom/kotlin"
PAGE = ROOT / "kotlin/README.md"
REFERENCE = ROOT / "docs/pages/functions.md"
HEADERS = (ROOT / "capi/include/ricemath_archgeom.h",
           ROOT / "capi/include/ricemath_arch_geom_uncertain.h")
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
SCALARS = {"double": "Double", "float": "Float", "long": "Long", "int": "Int",
           "boolean": "Boolean", "String": "String"}
ARRAYS = {"double": "DoubleArray", "float": "FloatArray", "long": "LongArray",
          "int": "IntArray"}
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "class"}
OUTER = ("ArchGeomException", "ErrorKind", "Measured", "PropagationOutputs",
         "PropagationResult", "PropagationWarning")
DOC = r"(?P<doc>/\*\*(?:(?!\*/).)*\*/)\s*"
METHOD = re.compile(DOC + r"public static (?P<ret>[\w.<>\[\]]+) (?P<name>\w+)"
                    r"\((?P<params>[^)]*)\)\s*\{", re.DOTALL)
RECORD = re.compile(DOC + r"public record (?P<name>\w+)\(", re.DOTALL)
CLASS = re.compile(DOC + r"public (?:final )?(?:class|enum|record) (?P<name>\w+)", re.DOTALL)
C_NAME = re.compile(r"(?m)^(?:int32_t|const char \*)\s*(rm_arch_?geom_\w+)\(")
REASONS = {
    "error_kind": "The package turns a status code into an ErrorKind inside the exception.",
    "stair_design": "It gives a record of several results; the single calls that it joins "
                    "are in this package.",
    "roof_areas": "It gives a record of several results; the single calls that it joins "
                  "are in this package.",
    "truncated_prism_volume_": "The Java package has no uncertain call of this function.",
    "note_text": "The package turns a note code into a warning text inside the result.",
}


@dataclass
class Method:
    """A public static method of the Java class ArchGeom."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str


def read(path: Path) -> str:
    """Read a text file."""
    return path.read_text(encoding="utf-8")


def parse_params(text: str) -> list[tuple[str, str]]:
    """Split the parameter text of a Java method into pairs of type and name."""
    pairs = []
    for part in text.split(","):
        words = part.split()
        if words:
            pairs.append((" ".join(words[:-1]), words[-1]))
    return pairs


def java_methods() -> list[Method]:
    """Read the public static methods of ArchGeom.java in file order."""
    text = read(JAVA / "ArchGeom.java")
    return [Method(m["name"], m["ret"], parse_params(m["params"]), m["doc"])
            for m in METHOD.finditer(text)]


def java_records() -> list[tuple[str, str]]:
    """Read the nested records of ArchGeom.java as pairs of name and documentation."""
    return [(m["name"], m["doc"]) for m in RECORD.finditer(read(JAVA / "ArchGeom.java"))]


def doc_lines(doc: str) -> list[str]:
    """Strip the comment marks of a Javadoc block."""
    body = doc.removeprefix("/**").removesuffix("*/")
    lines = [re.sub(r"^\s*\*? ?", "", line).rstrip() for line in body.splitlines()]
    text = "\n".join(lines).strip()
    return re.sub(r"\{@(?:code|link|linkplain) ([^}]*)\}", r"`\1`", text).splitlines()


def doc_parts(doc: str) -> tuple[str, list[tuple[str, str]]]:
    """Split a Javadoc block into its description and its tags as pairs of tag and text."""
    description: list[str] = []
    tags: list[list[str]] = []
    for line in doc_lines(doc):
        if line.startswith("@"):
            tag, _, rest = line.partition(" ")
            tags.append([tag, rest.strip()])
        elif tags:
            tags[-1][1] = (tags[-1][1] + " " + line.strip()).strip()
        else:
            description.append(line)
    return "\n".join(description).strip(), [(tag, text) for tag, text in tags]


def kdoc(doc: str) -> list[str]:
    """Write a KDoc block from a Javadoc block."""
    description, tags = doc_parts(doc)
    out = ["/**"]
    out.extend(f" * {line}".rstrip() for line in description.splitlines())
    if tags:
        out.append(" *")
    for tag, text in tags:
        out.append(f" * {tag} {text}".rstrip())
    out.append(" */")
    return out


def camel(snake: str) -> str:
    """Turn a snake case name into a lower camel case name."""
    first, *rest = snake.split("_")
    return first + "".join(word.capitalize() for word in rest)


def kotlin_type(java: str) -> str:
    """Give the Kotlin type of a Java type."""
    base = java.removesuffix("[][]").removesuffix("[]")
    dims = (len(java) - len(base)) // 2
    if dims == 0:
        return SCALARS.get(base, base)
    if dims == 1:
        return ARRAYS[base]
    return f"Array<{ARRAYS[base]}>"


def safe(name: str) -> str:
    """Quote a name that is a Kotlin keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def param_text(java: str, name: str) -> str:
    """Write one Kotlin parameter, with the default of the correlation matrix."""
    if name == "correlation":
        return f"{name}: Array<DoubleArray>? = null"
    return f"{safe(name)}: {kotlin_type(java)}"


def signature(method: Method) -> str:
    """Write the Kotlin signature of a wrapper function, without the body."""
    params = ", ".join(starmap(param_text, method.params))
    return f"{method.name}({params}): {kotlin_type(method.ret)}"


def render_function(method: Method) -> list[str]:
    """Write one wrapper function with its KDoc."""
    args = ", ".join(safe(n) for _, n in method.params)
    return [*kdoc(method.doc), f"fun {signature(method)} =",
            f"    ArchGeom.{method.name}({args})", ""]


def render_functions(methods: list[Method]) -> str:
    """Write Functions.kt."""
    head = [BANNER.rstrip(), "", "package com.ricemath.archgeom.kotlin", "",
            "import com.ricemath.archgeom.ArchGeom", ""]
    body = [line for method in methods for line in render_function(method)]
    return "\n".join([*head, *body])


def first_sentence(doc: str) -> str:
    """Give the description of a Javadoc block."""
    return doc_parts(doc)[0]


def render_types() -> str:
    """Write Types.kt: one alias for each Java type and the helper of a measured value."""
    out = [BANNER.rstrip(), "", "package com.ricemath.archgeom.kotlin", "",
           "import com.ricemath.archgeom.ArchGeom", ""]
    classes = {m["name"]: m["doc"] for m in CLASS.finditer(
        "\n".join(read(JAVA / f"{name}.java") for name in OUTER))}
    for name in OUTER:
        out.extend(["/**", f" * {first_sentence(classes[name])}", " */",
                    f"typealias {name} = com.ricemath.archgeom.{name}", ""])
    for name, doc in java_records():
        out.extend(["/**", f" * {first_sentence(doc)}", " */",
                    f"typealias {name} = ArchGeom.{name}", ""])
    out.extend(["/**", " * Makes a measured value.", " *", " * @param value the value",
                " * @param stdDev the standard deviation, finite and not negative",
                " * @return the measured value", " */",
                "fun measured(value: Double, stdDev: Double = 0.0): Measured =",
                "    Measured(value, stdDev)", ""])
    return "\n".join(out)


def header_names() -> list[str]:
    """Read the function names of the C headers."""
    names = []
    for header in HEADERS:
        names.extend(C_NAME.findall(read(header)))
    return names


def covered(name: str, methods: list[Method]) -> bool:
    """Tell whether a C function has a call in the wrapper."""
    rest = re.sub(r"^rm_arch_?geom_", "", name)
    uncertain = rest.endswith("_u")
    rest = rest.removesuffix("_u")
    single = rest.endswith("_f32")
    rest = rest.removesuffix("_f32")
    propagate = rest.endswith("_propagate")
    rest = rest.removesuffix("_propagate")
    wanted = "libraryVersion" if rest == "version" else camel(rest)
    wanted += "Propagate" if propagate else ""
    found = [m for m in methods if m.name == wanted]
    if rest == "version":
        return bool(found)
    if (uncertain or propagate) and single:
        return False
    if propagate:
        return bool(found)
    kinds = [t for m in found for t, _ in m.params]
    if uncertain:
        return any(t.startswith("Measured") for t in kinds)
    return any("float" in t for t in kinds) if single else any("double" in t for t in kinds)


def reason_for(name: str) -> str:
    """Give the reason that a C function has no call in the wrapper."""
    if name.endswith(("_ratio", "_i64")):
        return "The forms of this language come with its own task."
    for key, reason in REASONS.items():
        if key in name:
            return reason
    if name.endswith(("_f32_u", "_propagate_f32")):
        return "The Java package has only a double form of this uncertain call."
    return "The Java package has no call for this function."


def missing_lines(methods: list[Method]) -> str:
    """Write the lines of the file not-in-this-package.tsv."""
    return "".join(f"{n}\t{reason_for(n)}\n" for n in header_names()
                   if not covered(n, methods))


@dataclass
class Entry:
    """One function of the reference page."""

    name: str
    plain: str
    inputs: str
    result: str


def reference_entries() -> list[Entry]:
    """Read the functions of docs/pages/functions.md that have no Availability line."""
    text = read(REFERENCE)
    heads = list(re.finditer(r"^### +`?([\w:]+)`?(?:\(\))? *$", text, re.MULTILINE))
    entries = []
    for head in heads:
        block = re.split(r"^#{1,3} +", text[head.end():], maxsplit=1, flags=re.MULTILINE)[0]
        if "**Availability:**" in block:
            continue
        found = {label: re.search(rf"\*\*{label}:\*\* ?([^\n]*)", block)
                 for label in ("In plain words", "Inputs", "Result")}
        if not all(found.values()):
            continue
        entries.append(Entry(head[1], *(found[k][1].strip()  # type: ignore[index]
                                        for k in ("In plain words", "Inputs", "Result"))))
    return entries


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "\\|")


def group(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the wrapper functions by name."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(method.name, []).append(method)
    return groups


def main_form(here: list[Method]) -> Method:
    """Pick the Double form of a function, or its first form."""
    return next((m for m in here if any("double" in t for t, _ in m.params)), here[0])


def forms(name: str, groups: dict[str, list[Method]]) -> str:
    """Name the forms of a function that share its table line."""
    here = groups[name]
    kinds = [t for m in here for t, _ in m.params]
    parts = []
    if any("float" in t for t in kinds):
        parts.append("a `Float` form")
    if any(t.startswith("Measured") for t in kinds):
        parts.append("a `Measured` form that gives a standard deviation")
    if name + "Propagate" in groups:
        parts.append(f"`{name}Propagate`")
    return "Also " + ", ".join(parts) + "." if parts else ""


def table_rows(entries: list[Entry],
               groups: dict[str, list[Method]]) -> tuple[list[str], list[str]]:
    """Write the table lines and the names that this package does not have."""
    rows, absent = [], []
    seen = set()
    for entry in entries:
        name = camel(entry.name)
        if name not in groups:
            absent.append(entry.name)
            reason = "The Java package has no whole-column call."
            if re.search("bulk|batch", entry.name):
                rows.append(f"| `{entry.name}` | Not in this package. | {reason} |")
            continue
        seen.add(name)
        plain = main_form(groups[name])
        rows.append(f"| `{signature(plain)}` {forms(name, groups)} | "
                    f"{cell(entry.inputs)} | {cell(entry.result)} |")
    for name, here in groups.items():
        if name in seen or name.endswith("Propagate") or name in {camel(e.name) for e in entries}:
            continue
        first = here[0]
        _, tags = doc_parts(first.doc)
        inputs = "; ".join(t.partition(" ")[2] for tag, t in tags if tag == "@param")
        result = next((t for tag, t in tags if tag == "@return"), first.ret)
        rows.append(f"| `{signature(first)}` {forms(name, groups)} | {cell(inputs)} | "
                    f"{cell(result)} |")
    return rows, absent


def render_sections(entries: list[Entry], groups: dict[str, list[Method]]) -> list[str]:
    """Write one section for each function that the reference page names."""
    out = []
    for entry in entries:
        name = camel(entry.name)
        if name in groups:
            first = main_form(groups[name])
            out.extend([f"### {name}", "", f"**Kotlin:** `{signature(first)}`", "",
                        f"**In plain words:** {entry.plain}", ""])
    return out


def render_table(methods: list[Method]) -> str:
    """Write the generated part of the page, with its markers."""
    groups = group(methods)
    entries = reference_entries()
    rows, absent = table_rows(entries, groups)
    out = [START, "", "| Call | Inputs | Result |", "|---|---|---|", *rows, ""]
    if absent:
        out.extend([f"Not in this language: {', '.join(absent)}", ""])
    out.extend(render_sections(entries, groups))
    out.append(END)
    return "\n".join(out)


def render_page() -> str:
    """Write the page with a new generated part."""
    text = read(PAGE)
    start, end = text.index(START), text.index(END) + len(END)
    return text[:start] + render_table(java_methods()) + text[end:]


def example_files(text: str) -> dict[str, str]:
    """Read each Kotlin example of the page and its output as file names and texts."""
    fences = re.findall(r"^```(\w*)\n(.*?)^```$", text, re.DOTALL | re.MULTILINE)
    files = {}
    count = 0
    for index, (lang, code) in enumerate(fences):
        if lang != "kotlin" or "fun main" not in code:
            continue
        count += 1
        files[f"Example{count}.kt"] = code
        files[f"Example{count}.out"] = next(c for lg, c in fences[index + 1:] if lg == "")
    return files


def outputs() -> dict[Path, str]:
    """Write all generated files in memory."""
    methods = java_methods()
    return {KOTLIN / "Types.kt": render_types(), KOTLIN / "Functions.kt":
            render_functions(methods), PAGE: render_page()}


def main(args: list[str]) -> int:
    """Run the generator."""
    if args == ["--missing"]:
        sys.stdout.write(missing_lines(java_methods()))
        return 0
    if len(args) == 2 and args[0] == "--examples":
        folder = Path(args[1])
        folder.mkdir(parents=True, exist_ok=True)
        for name, text in example_files(read(PAGE)).items():
            (folder / name).write_text(text, encoding="utf-8")
        return 0
    files = outputs()
    if args == ["--check"]:
        stale = [str(p.relative_to(ROOT)) for p, t in files.items()
                 if not p.exists() or read(p) != t]
        message = "tools/gen_kotlin.py: out of date: " + ", ".join(stale)
        if stale:
            sys.stderr.write(message + "\n")
        return int(bool(stale))
    if args:
        sys.stderr.write("usage: gen_kotlin.py [--check | --missing | --examples DIR]\n")
        return 2
    KOTLIN.mkdir(parents=True, exist_ok=True)
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
