"""Write the Swift wrappers, the replay calls and the function table from the C headers.

Use ``python3 -I tools/gen_swift.py`` to write the files and ``--check`` to find a difference.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_archgeom.h", "capi/include/ricemath_arch_geom_uncertain.h")
SOURCES = "swift/Sources/RiceMathArchGeom"
REPLAY_FILE = "swift/tests/RiceMathArchGeomTests/ReplayCalls.swift"
PAGE = "swift/README.md"
PAGE_BEGIN = "<!-- functions:begin -->"
PAGE_END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
PRELUDE_CALLS = {
    "rm_archgeom_error_kind",
    "rm_archgeom_error_kind_name",
    "rm_archgeom_version",
    "rm_arch_geom_note_text",
}
PAIRED = {"vertices", "outer", "clip"}
FIXED_COUNTS = {"truncated_prism_volume": {"vertices": 6, "heights": 3}}
REASON_PROPAGATE = (
    "The call takes a correlation matrix and writes a gradient. "
    "Use the call with Measured inputs for independent inputs."
)
REASON_BUFFER = (
    "The call writes into caller-owned buffers and has a size protocol. "
    "It is not in this release."
)
REASON_POINTERS = "The call takes a list of ring pointers. It is not in this release."
UNITS = {
    "rise": "length", "run": "length", "span": "length", "chord": "length", "length": "length",
    "width": "length", "height": "length", "radius": "length", "tread": "length",
    "r1": "length", "r2": "length", "overhang": "length", "landing": "length",
    "projection": "length", "gap": "length", "distance": "length", "spacing": "length",
    "total_rise": "length", "total_run": "length", "max_riser": "length", "tread_depth": "length",
    "landing_depth": "length", "max_flight_rise": "length", "max_run_rise": "length",
    "centre_radius": "length", "walkline_radius": "length", "opening_height": "length",
    "opening_start": "length", "min_clear": "length", "inner_distance": "length",
    "stair_width": "length", "walkline_distance": "length", "winder_rise": "length",
    "fin_projection": "length", "z0": "length", "datum": "length", "dx": "length",
    "dy": "length", "x1": "length", "y1": "length", "x2": "length", "y2": "length",
    "x3": "length", "y3": "length", "h1": "length", "h2": "length", "h3": "length",
    "riser": "length", "plan_area": "area", "a1": "area", "a2": "area", "am": "area",
    "pitch": "rise per run", "pitch_a": "rise per run", "pitch_b": "rise per run",
    "max_slope": "rise per run", "running": "rise per run", "cross": "rise per run",
    "gx": "rise per length", "gy": "rise per length",
    "angle": "radian", "azimuth": "radian", "altitude": "radian", "wall_azimuth": "radian",
    "vertical_angle": "radian", "horizontal_angle": "radian", "corner": "radian",
    "turn": "radian", "opening_angle": "radian", "fraction": "none", "miter_limit": "none",
    "vertices": "length, x and y pairs", "heights": "length", "outer": "length, x and y pairs",
    "limits": "limits record", "kind": "roof kind", "miter": "none",
}


@dataclass(frozen=True)
class Param:
    """Hold one parameter of a C function."""

    ctype: str
    name: str
    stars: int
    const: bool


@dataclass
class Func:
    """Hold one C function with its comment."""

    name: str
    params: list[Param]
    comment: str


@dataclass
class Struct:
    """Hold one C struct typedef."""

    cname: str
    fields: list[tuple[str, str]]


@dataclass
class Model:
    """Hold the parsed headers."""

    structs: dict[str, Struct] = field(default_factory=dict)
    funcs: list[Func] = field(default_factory=list)


def camel(snake: str) -> str:
    """Return lowerCamelCase of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in tail)


def upper_camel(snake: str) -> str:
    """Return UpperCamelCase of a snake case name."""
    text = camel(snake)
    return text[:1].upper() + text[1:]


def short_name(cname: str) -> str:
    """Strip the library prefix from a C name."""
    return re.sub(r"^rm_(?:archgeom_|arch_geom_)?", "", cname)


def type_name(cname: str) -> str:
    """Return the Swift type name of a C typedef."""
    return upper_camel(short_name(cname))


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    const = bool(re.search(r"\bconst\b", text))
    stars = text.count("*")
    words = re.sub(r"\bconst\b", " ", text.replace("*", " ")).split()
    return Param(" ".join(words[:-1]), words[-1], stars, const)


def parse_fields(body: str) -> list[tuple[str, str]]:
    """Parse the fields of a struct body."""
    fields: list[tuple[str, str]] = []
    for part in body.split(";"):
        words = part.replace(",", " ").split()
        if len(words) >= 2:
            fields.extend((words[0], name) for name in words[1:])
    return fields


def parse_headers(texts: list[str]) -> Model:
    """Parse the typedefs and the functions of the headers."""
    model = Model()
    for text in texts:
        for match in re.finditer(r"typedef struct \{([^}]*)\} (\w+);", text):
            if "[" not in match[1] and match[2] != "rm_ratio":
                model.structs[match[2]] = Struct(match[2], parse_fields(match[1]))
        lines = text.splitlines()
        for number, line in enumerate(lines):
            found = re.match(r"^(?:int32_t|const char \*) ?(rm_\w+)\((.*)\);$", line)
            if not found:
                continue
            previous = lines[number - 1] if number else ""
            comment = ""
            if previous.startswith("/* ") and previous.endswith(" */"):
                comment = previous[3:-3]
            raw = [] if found[2] in ("void", "") else found[2].split(",")
            model.funcs.append(Func(found[1], [parse_param(p) for p in raw], comment))
    return model


def real_type(ctype: str) -> str | None:
    """Return the Swift real type of a C type, or None."""
    return {"double": "Double", "float": "Float"}.get(ctype)


def base_name(func: Func) -> str:
    """Return the snake case base name of a function."""
    name = short_name(func.name)
    return re.sub(r"(?:_f32)?(?:_u)?$", "", name)


def is_f32(func: Func) -> bool:
    """Return whether the function is a float form."""
    return "_f32" in func.name


def is_measured(func: Func) -> bool:
    """Return whether the function is a measured form."""
    return func.name.endswith(("_u", "_u_f32")) or "_f32_u" in func.name


def unsupported_reason(func: Func) -> str | None:
    """Return why a function has no wrapper, or None."""
    if func.name.endswith(("_ratio", "_i64")):
        return "The forms of this language come with its own task."
    if "_propagate" in func.name:
        return REASON_PROPAGATE
    if any(p.stars > 1 for p in func.params):
        return REASON_POINTERS
    outputs = [p for p in func.params if p.stars and not p.const]
    if len(outputs) != 2:
        return REASON_BUFFER
    result = outputs[0]
    if result.ctype == "size_t" or any(p.ctype == "size_t" and p.stars for p in func.params):
        return REASON_BUFFER
    return None


@dataclass
class Body:
    """Hold the pieces of one wrapper."""

    labels: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    arrays: list[tuple[str, str]] = field(default_factory=list)
    result: str = ""
    returns: str = ""


def array_arg(func: Func, params: list[Param], index: int, body: Body) -> int:
    """Add an array parameter and return the number of parameters used."""
    param = params[index]
    swift = real_type(param.ctype) or "Double"
    body.labels.append(f"{camel(param.name)}: [{swift}]")
    name = camel(param.name)
    fixed = FIXED_COUNTS.get(base_name(func), {}).get(param.name)
    if fixed is not None:
        body.setup.append(
            f"guard {name}.count == {fixed} else {{ throw ArchGeomError.count("
            f'"{param.name}", expected: {fixed}, found: {name}.count) }}')
        body.args.append(f"p_{name}.baseAddress")
        body.arrays.append((name, f"p_{name}"))
        return 1
    divisor = " / 2" if param.name in PAIRED else ""
    body.args.extend([f"p_{name}.baseAddress", f"p_{name}.count{divisor}"])
    body.arrays.append((name, f"p_{name}"))
    return 2


def scalar_arg(func: Func, param: Param, body: Body) -> None:
    """Add a by-value parameter."""
    name = camel(param.name)
    real = real_type(param.ctype)
    if real:
        body.labels.append(f"{name}: {real}")
        body.args.append(name)
    elif param.ctype == "size_t":
        body.labels.append(f"{name}: Int")
        body.args.append(name)
    elif param.ctype == "int32_t" and param.name == "kind" and "roof_areas" in func.name:
        body.labels.append(f"{name}: RoofKind")
        body.args.append(f"{name}.rawValue")
    else:
        body.labels.append(f"{name}: {type_name(param.ctype)}")
        body.args.append(f"{name}.c")


def output_arg(param: Param, body: Body) -> None:
    """Add the result parameter."""
    real = real_type(param.ctype)
    if real:
        body.setup.append(f"var out: {real} = 0")
        body.result = real
        body.returns = "out"
    else:
        body.setup.append(f"var out = {param.ctype}()")
        body.result = type_name(param.ctype)
        body.returns = f"{body.result}(out)"
    body.args.append("&out")


def build_body(func: Func) -> Body:
    """Plan the wrapper of one supported function."""
    body = Body()
    params = [p for p in func.params if p.ctype != "rm_archgeom_error_detail"]
    index = 0
    while index < len(params):
        param = params[index]
        name = camel(param.name)
        if param.stars and not param.const:
            output_arg(param, body)
        elif param.stars and real_type(param.ctype):
            index += array_arg(func, params, index, body) - 1
        elif param.stars:
            body.labels.append(f"{name}: {type_name(param.ctype)}")
            body.setup.append(f"var c_{name} = {name}.c")
            body.args.append(f"&c_{name}")
        else:
            scalar_arg(func, param, body)
        index += 1
    return body


def function_text(func: Func) -> str:
    """Write the Swift wrapper of one function."""
    body = build_body(func)
    name = camel(base_name(func))
    lines = [f"/// {func.comment}" if func.comment else f"/// Calls `{func.name}`."]
    lines.append(f"public func {name}({', '.join(body.labels)}) throws -> {body.result} {{")
    lines.extend(f"    {line}" for line in body.setup)
    depth = 1
    for source, pointer in body.arrays:
        lines.append(f"{'    ' * depth}try {source}.withUnsafeBufferPointer {{ {pointer} in")
        depth += 1
    call = ", ".join([*body.args, "$0"])
    lines.append(f"{'    ' * depth}try callChecked {{ {func.name}({call}) }}")
    for _ in body.arrays:
        depth -= 1
        lines.append(f"{'    ' * depth}}}")
    lines.extend((f"    return {body.returns}", "}"))
    return "\n".join(lines) + "\n"


def swift_field_type(ctype: str, name: str, model: Model) -> str:
    """Return the Swift type of a struct field."""
    real = real_type(ctype)
    if real:
        return real
    if ctype == "uint32_t":
        return "UInt32"
    if ctype in model.structs:
        return type_name(ctype)
    return "Bool" if name.endswith("_ok") or name.startswith("has_") else "Int32"


def field_to_swift(ctype: str, name: str, model: Model) -> str:
    """Return the expression that reads a C field."""
    kind = swift_field_type(ctype, name, model)
    if kind == "Bool":
        return f"c.{name} != 0"
    if ctype in model.structs:
        return f"{kind}(c.{name})"
    return f"c.{name}"


def field_to_c(ctype: str, name: str, model: Model) -> str:
    """Return the expression that writes a C field."""
    kind = swift_field_type(ctype, name, model)
    if kind == "Bool":
        return f"{camel(name)} ? 1 : 0"
    if ctype in model.structs:
        return f"{camel(name)}.c"
    return camel(name)


def field_values(ctype: str, name: str, model: Model) -> str:
    """Return the Double list expression of a field."""
    kind = swift_field_type(ctype, name, model)
    if kind == "Bool":
        return f"[{camel(name)} ? 1 : 0]"
    if ctype in model.structs:
        return f"{camel(name)}.values"
    return f"[Double({camel(name)})]"


def struct_text(struct: Struct, model: Model) -> str:
    """Write one Swift struct for a C struct."""
    name = type_name(struct.cname)
    lines = [f"/// The Swift form of `{struct.cname}`.",
             f"public struct {name}: Sendable, Equatable {{"]
    params = []
    for ctype, cfield in struct.fields:
        kind = swift_field_type(ctype, cfield, model)
        lines.append(f"    public var {camel(cfield)}: {kind}")
        params.append(f"{camel(cfield)}: {kind}")
    lines.append(f"    public init({', '.join(params)}) {{")
    lines.extend(f"        self.{camel(f)} = {camel(f)}" for _, f in struct.fields)
    lines.extend(("    }", f"    init(_ c: {struct.cname}) {{"))
    lines.extend(f"        {camel(f)} = {field_to_swift(t, f, model)}" for t, f in struct.fields)
    lines.append("    }")
    writes = ", ".join(f"{f}: {field_to_c(t, f, model)}" for t, f in struct.fields)
    lines.extend((
        f"    var c: {struct.cname} {{ {struct.cname}({writes}) }}",
        "    /// The numbers of the record in the order of the C struct.",
        "    public var values: [Double] {",
        "        var all: [Double] = []",
    ))
    for ctype, cfield in struct.fields:
        lines.append(f"        all += {field_values(ctype, cfield, model)}")
    lines.extend(("        return all", "    }", "}"))
    return "\n".join(lines) + "\n"


PRELUDE = """import CRiceMathArchGeom

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case notFinite = 2
    case nullPointer = 3
    case panic = 4
    case unknown = 5
    case badStdDev = 6
    case badCorrelation = 7
    case unavailable = 8

    /// The name of the kind that the C library gives.
    public var name: String {
        String(cString: rm_archgeom_error_kind_name(rawValue))
    }
}

/// An error of the C library: the kind, the code, the field and the reason.
public struct ArchGeomError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The raw code: kind plus 256 times the place of the argument.
    public let code: Int32
    /// The name of the input that caused the error, or an empty text.
    public let field: String
    /// The reason in plain words.
    public let reason: String

    public var description: String { "\\(kind.name): \\(field): \\(reason)" }

    init(code: Int32, field: String, reason: String) {
        self.code = code
        self.field = field
        self.reason = reason
        kind = ErrorKind(rawValue: rm_archgeom_error_kind(code)) ?? .unknown
    }

    static func count(_ field: String, expected: Int, found: Int) -> ArchGeomError {
        ArchGeomError(
            code: ErrorKind.invalidInput.rawValue, field: field,
            reason: "expected \\(expected) numbers, found \\(found)")
    }
}

private func text<T>(_ value: inout T) -> String {
    withUnsafeBytes(of: &value) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func callChecked(_ body: (UnsafeMutablePointer<rm_archgeom_error_detail>) -> Int32) throws {
    var detail = rm_archgeom_error_detail()
    let code = withUnsafeMutablePointer(to: &detail) { body($0) }
    if code != 0 {
        throw ArchGeomError(code: code, field: text(&detail.field), reason: text(&detail.reason))
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_archgeom_version())
}

/// The kind of a roof.
public enum RoofKind: Int32, Sendable {
    case gable = 0
    case hip = 1
}

/// The text of the note of a measured result, or nil when there is no note.
public func noteText(_ note: Int32) -> String? {
    guard note != 0, let pointer = rm_arch_geom_note_text(note) else { return nil }
    return String(cString: pointer)
}

extension MeasuredOut {
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { RiceMathArchGeom.noteText(note) }
}

extension MeasuredOutF32 {
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { RiceMathArchGeom.noteText(note) }
}
"""


def load_model() -> Model:
    """Read the headers of the repository."""
    return parse_headers([(ROOT / path).read_text() for path in HEADERS])


def wrapper_funcs(model: Model) -> tuple[list[Func], dict[str, str]]:
    """Split the functions into wrapped ones and left out ones with the reason."""
    wrapped: list[Func] = []
    left: dict[str, str] = {}
    for func in model.funcs:
        if func.name in PRELUDE_CALLS:
            continue
        reason = unsupported_reason(func)
        if reason:
            left[func.name] = reason
        else:
            wrapped.append(func)
    return wrapped, left


def special_replay_args(name: str, suffix: str) -> list[str] | None:
    """Return the argument expressions of a call whose case columns need a mapping."""
    if name == "stair_check":
        limits = ", ".join(f"{camel(n)}: r({i})" for i, n in enumerate(
            ["riser_min", "riser_max", "tread_min", "tread_max", "step_sum_min", "step_sum_max"],
            start=2))
        return ["riser: r(0)", "tread: r(1)", f"limits: StairLimits{suffix}({limits})"]
    if name == "polygon_props":
        return ["vertices: even(a, 0).map { r($0) }"]
    if name == "polygon_volume_under_plane":
        return ["vertices: even(a, 3).map { r($0) }", "z0: r(0)", "gx: r(1)", "gy: r(2)"]
    if name == "overhang_fins_shade":
        plate = ", ".join(f"{camel(n)}: r({i})" for i, n in enumerate(
            ["projection", "gap", "left", "right"]))
        return [f"overhang: FiniteOverhang{suffix}({plate})", "finProjection: r(4)",
                "width: r(5)", "height: r(6)", "verticalAngle: r(11)", "horizontalAngle: r(12)"]
    return None


def replay_args(func: Func) -> list[str] | None:
    """Return the argument expressions of a replay call, or None."""
    special = special_replay_args(base_name(func), "F32" if is_f32(func) else "")
    if special is not None:
        return special
    if any(p.stars and p.const for p in func.params):
        return None
    params = [p for p in func.params if not p.stars]
    if all(real_type(p.ctype) for p in params):
        return [f"{camel(p.name)}: r({i})" for i, p in enumerate(params)]
    return None


def replay_text(wrapped: list[Func]) -> str:
    """Write the replay call table of the tests."""
    lines = [BANNER, "import RiceMathArchGeom", "",
             "func even(_ a: [Double], _ from: Int) -> [Int] {",
             "    Array(stride(from: from, to: from + (a.count - from) / 2 * 2, by: 1))", "}", ""]
    named: set[str] = set()
    for f32 in (False, True):
        title = "Float" if f32 else "Double"
        suffix = "F32" if f32 else "F64"
        lines.extend((
            f"/// Calls the {title} form of a function by its C name, or returns nil.",
            f"func replayCall{suffix}(_ name: String, _ a: [Double]) throws -> [Double]? {{",
        ))
        lines.extend((
            f"    func r(_ i: Int) -> {title} {{ {title}(a[i]) }}",
            "    switch name {",
        ))
        for func in wrapped:
            if is_f32(func) != f32 or is_measured(func):
                continue
            args = replay_args(func)
            if args is None:
                continue
            named.add(base_name(func))
            call = f"{camel(base_name(func))}({', '.join(args)})"
            scalar = build_body(func).result in ("Double", "Float")
            result = "[Double(value)]" if scalar else "value.values"
            lines.extend((
                f'    case "{base_name(func)}":',
                f"        let value = try {call}",
                f"        return {result}",
            ))
        lines.append("    default: return nil")
        lines.extend(("    }", "}", ""))
    lines.append("let replayNames: [String] = ["
                 + ", ".join(f'"{n}"' for n in sorted(named)) + "]")
    return "\n".join(lines).replace("\n\n\n", "\n\n") + "\n"


def unit_of(name: str) -> str:
    """Return the unit word of an input name."""
    return UNITS.get(name, "number")


def table_inputs(func: Func) -> str:
    """Write the inputs of a table line, with their units."""
    items = []
    for param in func.params:
        if param.ctype == "rm_archgeom_error_detail" or (param.stars and not param.const):
            continue
        if param.name.endswith(("_len", "_count")):
            continue
        items.append(f"`{camel(param.name)}` ({unit_of(param.name)})")
    return ", ".join(items) or "none"


def table_lines(model: Model, left: dict[str, str]) -> list[str]:
    """Write the table of the functions, one line for each base name."""
    groups: dict[str, list[Func]] = {}
    for func in model.funcs:
        if func.name not in PRELUDE_CALLS:
            groups.setdefault(base_name(func), []).append(func)
    lines = ["| Swift call | Inputs (unit) | Result (unit) | Forms |", "|---|---|---|---|"]
    for name, funcs in sorted(groups.items()):
        first = next((f for f in funcs if not is_f32(f) and not is_measured(f)), funcs[0])
        forms = []
        if any(f.name not in left and not is_f32(f) and not is_measured(f) for f in funcs):
            forms.append("Double")
        if any(f.name not in left and is_f32(f) and not is_measured(f) for f in funcs):
            forms.append("Float")
        if any(f.name not in left and is_measured(f) for f in funcs):
            forms.append("Measured and MeasuredF32")
        if not forms:
            forms.append(f"not in this package: {next(left[f.name] for f in funcs)}")
        elif any(f.name in left for f in funcs):
            forms.append("(propagate calls: not in this package)")
        result = first.comment.rstrip(".") or "see the C header"
        lines.append(f"| `{camel(name)}` | {table_inputs(first)} | {result} | {', '.join(forms)} |")
    return lines


def catalog_sections() -> dict[str, dict[str, str]]:
    """Read the function sections of docs/pages/functions.md that have no availability line."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    result: dict[str, dict[str, str]] = {}
    for chunk in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, block = chunk.partition("\n")
        block = re.split(r"^#{1,3} ", block, maxsplit=1, flags=re.MULTILINE)[0]
        if "**Availability:**" in block:
            continue
        found = {}
        for label in ("In plain words", "Inputs", "Result", "It fails when"):
            match = re.search(rf"\*\*{label}:\*\* ([^\n]+)", block)
            if match:
                found[label] = match[1]
        result[title.strip("` ()")] = found
    return result


def section_lines(wrapped: list[Func]) -> list[str]:
    """Write one section for each function of the shared catalog."""
    plain = {base_name(f) for f in wrapped if not is_f32(f) and not is_measured(f)}
    lines: list[str] = []
    missing = []
    for name, found in sorted(catalog_sections().items()):
        if name not in plain:
            missing.append(name)
            continue
        lines.extend([f"### {camel(name)}", ""])
        lines.extend((f"**Swift:** `{camel(name)}` has a `Double` form and a `Float` form.", ""))
        for label in ("In plain words", "Inputs", "Result", "It fails when"):
            if label in found:
                lines.extend([f"**{label}:** {found[label]}", ""])
    if missing:
        lines.append("Not in this language: " + ", ".join(missing))
    return lines


def page_text(model: Model, wrapped: list[Func], left: dict[str, str]) -> str:
    """Write the generated part of the page."""
    parts = ["### Function table", "", *table_lines(model, left), "",
             "### Function sections", "", *section_lines(wrapped)]
    return "\n".join(parts).rstrip("\n") + "\n"


def tsv_text(left: dict[str, str]) -> str:
    """Write the list of the functions that this package does not wrap."""
    return "".join(f"{name}\t{reason}\n" for name, reason in sorted(left.items()))


def outputs() -> dict[str, str]:
    """Return the text of every generated file, by path."""
    model = load_model()
    wrapped, left = wrapper_funcs(model)
    types = [struct_text(s, model) for s in model.structs.values()]
    functions = [function_text(f) for f in wrapped]
    result = {
        f"{SOURCES}/Errors.swift": BANNER + PRELUDE,
        f"{SOURCES}/Types.swift": BANNER + "\nimport CRiceMathArchGeom\n\n" + "\n".join(types),
        f"{SOURCES}/Functions.swift": BANNER + "\nimport CRiceMathArchGeom\n\n"
        + "\n".join(functions),
        REPLAY_FILE: replay_text(wrapped),
    }
    page = (ROOT / PAGE).read_text()
    head, _, rest = page.partition(PAGE_BEGIN + "\n")
    _, _, tail = rest.partition(PAGE_END)
    result[PAGE] = head + PAGE_BEGIN + "\n" + page_text(model, wrapped, left) + PAGE_END + tail
    result["swift/not-in-this-package.tsv"] = tsv_text(left)
    return result


def main(argv: list[str]) -> int:
    """Write the files, or with --check report each difference."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        target = ROOT / path
        current = target.read_text() if target.exists() else ""
        if current == text:
            continue
        if check:
            sys.stderr.write(f"gen_swift: {path} differs from the generator output\n")
            status = 1
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
