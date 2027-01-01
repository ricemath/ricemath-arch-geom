"""Generate the PHP package files from the C headers.

It writes php/src/declarations.h, php/src/ArchGeom.php, php/src/Uncertain.php,
php/src/Results.php and the function table of php/README.md. With --check it writes
nothing and fails when a file is not what it would write.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_pages import catalog_for_page, normalize

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_archgeom.h", "capi/include/ricemath_arch_geom_uncertain.h")
BEGIN = "<!-- php-functions:begin -->"
END = "<!-- php-functions:end -->"
BANNER = "DO NOT EDIT. Written by tools/gen_php.py from the C headers."
HAND_TYPES = {"rm_measured": "Measured", "rm_measured_f32": "Measured",
              "rm_measured_out": "MeasuredOut", "rm_measured_out_f32": "MeasuredOut"}
PAIR_ARRAYS = {"vertices", "outer", "clip"}
FIXED = {("truncated_prism_volume", "vertices"): 6, ("truncated_prism_volume", "heights"): 3}
SCALARS = {"double": "float", "float": "float", "int32_t": "int", "uint32_t": "int",
           "size_t": "int"}
# Wrappers written by hand in php/src/Buffers.php (the C call needs a caller buffer).
HAND_FUNCTIONS = {"hip_roof_framing": "Buffers::hipRoofFraming",
                  "window_grid_shade": "Buffers::windowGridShade"}


@dataclass(frozen=True)
class Proto:
    """One C prototype with its header comment."""

    name: str
    params: tuple[tuple[str, str], ...]
    comment: str


@dataclass(frozen=True)
class Struct:
    """One C typedef struct."""

    name: str
    fields: tuple[tuple[str, str], ...]


def camel(text: str) -> str:
    """Turn snake case into lower camel case."""
    head, *rest = text.split("_")
    return head + "".join(word.capitalize() for word in rest)


def pascal(text: str) -> str:
    """Turn snake case into upper camel case."""
    return "".join(word.capitalize() for word in text.split("_"))


def short(name: str) -> str:
    """Remove the C prefix from a function or type name."""
    return re.sub(r"^rm_arch_?geom_", "", name)


def split_params(text: str) -> tuple[tuple[str, str], ...]:
    """Split a C parameter list into type and name pairs."""
    result = []
    for part in text.split(","):
        match = re.match(r"\s*(.*?)\s*(\w+)\s*$", part)
        if part.strip() != "void" and match:
            result.append((match[1].replace(" *", " *").strip(), match[2]))
    return tuple(result)


def read_headers() -> tuple[list[Struct], list[Proto]]:
    """Read all typedef structs and prototypes of both headers."""
    structs: dict[str, Struct] = {}
    protos: list[Proto] = []
    for header in HEADERS:
        comment = ""
        for line in (ROOT / header).read_text().splitlines():
            if line.startswith("/* ") and line.endswith("*/"):
                comment = line[3:-3].strip()
                continue
            struct = re.match(r"typedef struct \{(.*)\} (\w+);$", line)
            proto = re.match(r"^(?:int32_t|const char \*)\s*(\w+)\((.*)\);$", line)
            if struct and struct[2] == "rm_ratio":
                continue
            if proto and proto[1].endswith(("_ratio", "_i64")):
                continue
            if struct:
                structs.setdefault(struct[2], Struct(struct[2], read_fields(struct[1])))
            elif proto:
                protos.append(Proto(proto[1], split_params(proto[2]), comment))
    return list(structs.values()), protos


def read_fields(body: str) -> tuple[tuple[str, str], ...]:
    """Read the fields of a struct body, also for `double a, b;`."""
    fields = []
    for declaration in body.split(";"):
        words = declaration.strip()
        if words:
            ctype, _, names = words.partition(" ")
            fields.extend((ctype, name.strip()) for name in names.split(","))
    return tuple(fields)


def declarations(structs: list[Struct], protos: list[Proto]) -> str:
    """Write the C declarations for FFI::cdef."""
    lines = [f"/* {BANNER} */", "/* One declaration for each type and function. */"]
    for struct in structs:
        body = " ".join(f"{ctype} {name};" for ctype, name in struct.fields)
        lines.append(f"typedef struct {{ {body} }} {struct.name};")
    for proto in protos:
        ret = "const char *" if proto.name.endswith(("note_text", "_version", "kind_name")) \
            else "int32_t "
        args = ", ".join(f"{ctype} {name}" for ctype, name in proto.params) or "void"
        lines.append(f"{ret}{proto.name}({args});")
    return "\n".join(lines) + "\n"


def php_class(ctype: str) -> str:
    """Name the PHP class of a C struct type."""
    base = ctype.removesuffix("_f32")
    return HAND_TYPES.get(ctype) or pascal(short(base))


def result_class(struct: Struct) -> str:
    """Write one readonly result or input class."""
    props = []
    for ctype, name in struct.fields:
        kind = HAND_TYPES.get(ctype) or ("bool" if is_flag(name) else SCALARS[ctype])
        props.append(f"        public {kind} ${camel(name)},")
    cname = php_class(struct.name)
    return (f"/** A {cname} value. */\nfinal readonly class {cname}\n{{\n"
            "    public function __construct(\n" + "\n".join(props) + "\n    ) {\n    }\n\n"
            "    /** @return list<float|int|bool|MeasuredOut> */\n"
            "    public function toArray(): array\n    {\n"
            "        return array_values(get_object_vars($this));\n    }\n}\n")


def is_flag(name: str) -> bool:
    """Tell if a C int field is a yes or no flag."""
    return name.endswith("_ok") or name.startswith("has_") or name == "facing"


def results_file(structs: list[Struct]) -> str:
    """Write php/src/Results.php."""
    seen: set[str] = set()
    blocks = []
    for struct in structs:
        cname = php_class(struct.name)
        if struct.name in HAND_TYPES or struct.name.endswith("error_detail") or cname in seen:
            continue
        seen.add(cname)
        blocks.append(result_class(struct))
    head = (f"<?php\n// {BANNER}\n\ndeclare(strict_types=1);\n\n"
            "namespace RiceMath\\ArchGeom;\n\n")
    return head + "\n".join(blocks)


@dataclass
class Call:
    """The pieces of one wrapper while it is built."""

    signature: list[str]
    setup: list[str]
    args: list[str]
    doc: list[str]


def array_len(name: str) -> str:
    """Give the PHP expression of the C length of an array."""
    var = "$" + camel(name)
    return f"intdiv(count({var}), 2)" if name in PAIR_ARRAYS else f"count({var})"


def add_param(call: Call, proto: Proto, index: int) -> bool:
    """Add one C parameter to the call. Return False when it needs a caller buffer."""
    ctype, name = proto.params[index]
    var = "$" + camel(name)
    base = ctype.removeprefix("const ").replace(" *", "").strip()
    if ctype in SCALARS:
        call.signature.append(f"{SCALARS[ctype]} {var}")
        call.args.append(var)
    elif ctype in HAND_TYPES:
        call.signature.append(f"Measured {var}")
        call.setup.append(f"${camel(name)}C = Native::measured($ffi, '{ctype}', {var});")
        call.args.append(f"${camel(name)}C")
    elif ctype.startswith("const ") and ctype.endswith(" *") and base.startswith("rm_"):
        add_struct_in(call, ctype, name)
    elif ctype.startswith("const ") and ctype.endswith(" *") and base in ("double", "float"):
        return add_array(call, proto, index)
    else:
        return False
    return True


def add_struct_in(call: Call, ctype: str, name: str) -> None:
    """Add a struct passed by const pointer."""
    base = ctype.removeprefix("const ").replace(" *", "").strip()
    var = "$" + camel(name)
    call.signature.append(f"{php_class(base)} {var}")
    struct = next(s for s in STRUCTS if s.name == base)
    call.setup.append(f"${camel(name)}C = $ffi->new('{base}');")
    for ftype, fname in struct.fields:
        target = f"${camel(name)}C->{fname}"
        source = f"{var}->{camel(fname)}"
        if ftype in HAND_TYPES:
            call.setup.extend(
                (
                    f"{target}->value = {source}->value;",
                    f"{target}->std_dev = {source}->stdDev;",
                )
            )
        else:
            call.setup.append(f"{target} = {source};")
    call.args.append(f"FFI::addr(${camel(name)}C)")


def add_array(call: Call, proto: Proto, index: int) -> bool:
    """Add a const number array, with its length parameter when the next one is a length."""
    ctype, name = proto.params[index]
    var = "$" + camel(name)
    ctor = "float" if "float" in ctype else "double"
    nxt = proto.params[index + 1] if index + 1 < len(proto.params) else ("", "")
    fixed = FIXED.get((short(proto.name).removesuffix("_f32"), name))
    if nxt[1] != name + "_len" and fixed is None:
        return False
    call.signature.append(f"array {var}")
    call.doc.append(f"@param list<int|float> {var}")
    exact = f", {fixed}" if fixed else ""
    call.setup.append(f"${camel(name)}C = Native::numbers($ffi, '{ctor}', {var}{exact});")
    call.args.append(f"${camel(name)}C")
    if nxt[1] == name + "_len":
        call.args.append(array_len(name))
    return True


def out_expression(ctype: str) -> tuple[str, str, str]:
    """Give the PHP return type, the C type and the read expression of the out parameter."""
    base = ctype.replace(" *", "").strip()
    if base in ("double", "float"):
        return "float", base, "$out->cdata"
    if base in HAND_TYPES:
        return "MeasuredOut", base, "MeasuredOut::fromC($out)"
    struct = next(s for s in STRUCTS if s.name == base)
    parts = []
    for ftype, fname in struct.fields:
        if ftype in HAND_TYPES:
            parts.append(f"MeasuredOut::fromC($out->{fname})")
        elif is_flag(fname):
            parts.append(f"$out->{fname} !== 0")
        else:
            parts.append(f"$out->{fname}")
    cname = php_class(base)
    return cname, base, f"new {cname}(" + ", ".join(parts) + ")"


def method(proto: Proto) -> str | None:
    """Write one wrapper method, or None when the function needs a caller buffer."""
    call = Call([], [], [], [])
    outs = [i for i, (_, n) in enumerate(proto.params) if n == "out"]
    if len(outs) != 1:
        return None
    for index in range(len(proto.params)):
        _, name = proto.params[index]
        after_array = name.endswith("_len") and proto.params[index - 1][1] == name[:-4]
        if name in ("out", "detail") or after_array:
            continue
        if not add_param(call, proto, index):
            return None
    rtype, ctype, read = out_expression(proto.params[outs[0]][0])
    call.setup.append(f"$out = $ffi->new('{ctype}');")
    args = ", ".join([*call.args, "FFI::addr($out)", "FFI::addr($detail)"])
    # Keep the C order: inputs first, then out and detail, as in every prototype.
    return render(proto, call, rtype, read, args)


def render(proto: Proto, call: Call, rtype: str, read: str, args: str) -> str:
    """Write the PHP text of one method."""
    docs = [proto.comment, *call.doc]
    doc = "\n".join(f"     * {line}" for line in docs if line)
    body = "\n".join(f"        {line}" for line in call.setup)
    sig = ", ".join(call.signature)
    return (f"    /**\n{doc}\n     */\n    public static function {camel(short(proto.name))}"
            f"({sig}): {rtype}\n    {{\n        $ffi = Native::ffi();\n{body}\n"
            "        $detail = $ffi->new('rm_archgeom_error_detail');\n"
            f"        $code = $ffi->{proto.name}({args});\n"
            "        Native::check($code, $detail);\n"
            f"        return {read};\n    }}\n")


def propagate(proto: Proto) -> str:
    """Write the wrapper of one _propagate call."""
    match = re.search(r"inputs: (.*?); outputs: (.*)$", proto.comment)
    n_in = len(match[1].split(",")) if match else 0
    n_out = len(match[2].split(",")) if match else 0
    sfx = "_f32" if "_f32" in proto.name else ""
    doc = (f"     * {proto.comment}\n     * @param list<Measured> $inputs exactly {n_in} values\n"
           "     * @param list<float>|null $correlation row-major, or null for independent inputs\n"
           f"     * @return list<MeasuredOut> {n_out} values")
    ctor = "float" if sfx else "double"
    return (f"    /**\n{doc}\n     */\n    public static function {camel(short(proto.name))}"
            "(array $inputs, ?array $correlation = null): array\n    {\n"
            f"        $ffi = Native::ffi();\n        $in = Native::measuredList($ffi, "
            f"'rm_measured{sfx}', $inputs, {n_in});\n"
            f"        $corr = Native::correlation($ffi, '{ctor}', $correlation, {n_in});\n"
            f"        $out = $ffi->new('rm_measured_out{sfx}[{n_out}]');\n"
            "        $detail = $ffi->new('rm_archgeom_error_detail');\n"
            f"        $code = $ffi->{proto.name}($in, $corr, $out, null, FFI::addr($detail));\n"
            "        Native::check($code, $detail);\n"
            f"        return Native::measuredOutList($out, {n_out});\n    }}\n")


def class_file(name: str, protos: list[Proto]) -> str:
    """Write one generated wrapper class."""
    methods = []
    for proto in protos:
        if proto.name.endswith(("_propagate", "_propagate_f32")):
            methods.append(propagate(proto))
        else:
            text = method(proto)
            if text:
                methods.append(text)
    extra = ""
    if name == "ArchGeom":
        extra = ("    /** The version of the C library. */\n"
                 "    public static function version(): string\n    {\n"
                 "        return Native::version();\n    }\n\n")
    return (f"<?php\n// {BANNER}\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\ArchGeom;\n\n"
            f"use FFI;\n\n/** The {name} calls. */\nfinal class {name}\n{{\n{extra}"
            + "\n".join(methods) + "}\n")


def catalog() -> dict[str, dict[str, str]]:
    """Read the sections of docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    result: dict[str, dict[str, str]] = {}
    for match in re.finditer(r"^### +`?([\w:]+)`?(?:\(\))? *$", text, re.MULTILINE):
        block = re.split(r"^#{1,3} +", text[match.end():], maxsplit=1, flags=re.MULTILINE)[0]
        fields = {}
        for label in ("In plain words", "Inputs", "Result"):
            found = re.search(rf"\*\*{label}:\*\* ([^\n]+)", block)
            fields[label] = found[1].replace("|", "/") if found else ""
        result[match[1]] = fields
    return result


def page_region(protos: list[Proto]) -> str:
    """Write the function table and sections between the markers."""
    names = {short(p.name).removesuffix("_f32").removesuffix("_u").removesuffix("_propagate")
             for p in protos if p.name.startswith("rm_arch_geom_")}
    plain = {short(p.name).removesuffix("_f32")
             for p in protos if p.name.startswith("rm_archgeom_")}
    wrapped = {p for p in plain if method(next(q for q in protos if q.name ==
                                               "rm_archgeom_" + p)) or p in HAND_FUNCTIONS}
    sections = catalog()
    rows, blocks, omitted = [], [], []
    for header, fields in sections.items():
        if header not in wrapped:
            omitted.append(header)
            continue
        mname = HAND_FUNCTIONS.get(header) or "ArchGeom::" + camel(header)
        forms = f"`{mname}`, `{mname}F32`"
        if header in names:
            forms += f", `Uncertain::{camel(header)}U`, `Uncertain::{camel(header)}Propagate`"
        rows.append(f"| {forms} | {fields['Inputs']} | {fields['Result']} |")
        blocks.append(f"### {header}\n\n**In plain words:** {fields['In plain words']}\n")
    table = ("| Calls | Inputs and units | Result and unit |\n|---|---|---|\n" + "\n".join(rows))
    reference = (ROOT / "docs/pages/functions.md").read_text()
    known = set(catalog_for_page(reference, "php/README.md"))
    language = [name for name in omitted if normalize(name) in known]
    listed = [line.split("\t")[0].removeprefix("rm_archgeom_").removesuffix("_f32")
              for line in (ROOT / "php/not-in-this-package.tsv").read_text().splitlines()]
    package = sorted(set(listed))
    note = ("Not in this language: " + ", ".join(language) + "\n\n"
            "Not in this package (the C library has them): " + ", ".join(package) + "\n")
    return "\n".join([BEGIN, "", table, "", *blocks, note, END])


def replace_region(text: str, region: str) -> str:
    """Put the generated region between the two markers of the page."""
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return head + region + tail


STRUCTS: list[Struct] = []


def outputs() -> dict[Path, str]:
    """Compute the text of every generated file."""
    structs, protos = read_headers()
    STRUCTS[:] = structs
    plain = [p for p in protos if p.name.startswith("rm_archgeom_")
             and not p.name.endswith(("error_kind", "error_kind_name", "_version"))]
    uncertain = [p for p in protos if p.name.startswith("rm_arch_geom_")
                 and not p.name.endswith("note_text")]
    files = {
        ROOT / "php/src/declarations.h": declarations(structs, protos),
        ROOT / "php/src/Results.php": results_file(structs),
        ROOT / "php/src/ArchGeom.php": class_file("ArchGeom", plain),
        ROOT / "php/src/Uncertain.php": class_file("Uncertain", uncertain),
    }
    page = ROOT / "php/README.md"
    if page.exists() and BEGIN in page.read_text():
        files[page] = replace_region(page.read_text(), page_region(protos))
    return files


def main() -> int:
    """Write the files, or with --check compare them."""
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] and not check:
        msg = "usage: gen_php.py [--check]"
        raise SystemExit(msg)
    stale = []
    for path, text in outputs().items():
        if path.exists() and path.read_text() == text:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if check and stale:
        print("gen_php: out of date: " + ", ".join(stale))
        return 1
    print("gen_php: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
