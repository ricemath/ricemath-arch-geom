"""Generate the MATLAB/Octave MEX gateway table and the ricemath.archgeom wrappers.

Reads capi/include/ricemath_archgeom.h and writes matlab/generated/. Standard library only.

    python3 -I tools/matlab/gen_mex.py                 write the generated files
    python3 -I tools/matlab/gen_mex.py --check         fail with a diff when they differ
    python3 -I tools/matlab/gen_mex.py --list          print the bound functions
    python3 -I tools/matlab/gen_mex.py --list-skipped  print the functions left out
"""

from __future__ import annotations

import difflib
import re
import sys
from dataclasses import dataclass
from pathlib import Path


@dataclass
class Function:
    """Parsed C function metadata shared by the wrapper and thunk generators."""

    name: str
    comment: str
    params: str
    f32: bool = False


Structs = dict[str, list[tuple[str, str]]]
Bound = list[tuple[Function, list[str], str]]

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_archgeom.h"
UNCERTAIN_HEADER = ROOT / "capi" / "include" / "ricemath_arch_geom_uncertain.h"
OUT = ROOT / "matlab" / "generated"
WRAP = OUT / "+ricemath" / "+archgeom"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
NOT_COMPUTING = ("error_kind", "error_kind_name", "version")
ANGLE_WORDS = ("angle", "azimuth", "altitude", "turn", "corner")
SLOPE_WORDS = ("pitch", "slope", "running", "cross")
AREA_NAMES = ("a1", "a2", "am", "plan_area")

SHAPES = {
    "polygon_props": (["vertices"], "rm_archgeom_polygon_props_result"),
    "polygon_volume_under_plane": (["vertices", "z0", "gx", "gy"], "double"),
    "polygon_with_holes_props": (
        ["outer", "holes"],
        "rm_archgeom_polygon_props_result",
    ),
    "grid_volume": (["heights", "columns", "dx", "dy", "datum"], "double"),
    "truncated_prism_volume": (["vertices", "heights"], "double"),
}
BUFFERS = {
    "hip_roof_framing": ["length", "width", "pitch", "spacing"],
    "window_grid_shade": [
        "projection",
        "gap",
        "left",
        "right",
        "fin_projection",
        "window_width",
        "window_height",
        "spacing_x",
        "spacing_y",
        "columns",
        "rows",
        "vertical_angle",
        "horizontal_angle",
    ],
}
POLYGON_TOOLS = {
    "polygon_clip_half_plane": ["vertices", "line_start", "line_end"],
    "polygon_clip_convex": ["vertices", "clip"],
    "polygon_offset": ["vertices", "distance", "miter_limit"],
    "polygon_triangulate": ["vertices"],
}
UNCERTAIN_NAMES: set[str] = set()
STRUCT_INPUTS = {
    "overhang_fins_shade": (0, "rm_archgeom_finite_overhang"),
    "stair_design": (3, "rm_archgeom_stair_limits"),
    "stair_check": (2, "rm_archgeom_stair_limits"),
    "finite_overhang_shade": (0, "rm_archgeom_finite_overhang"),
}


# The plain call takes arrays; the uncertain table has one number for each input. The caller
# passes the same arrays: a number array, or a struct array with the fields value and std_dev.
ARRAY_INPUT_FORMS = ("truncated_prism_volume",)


def parse(text: str) -> tuple[Structs, list[Function]]:
    """Return (structs, functions); a function is a dict with name, comment, params."""
    structs = {}
    for fields, name in re.findall(r"typedef struct \{(.*?)\} (\w+);", text):
        items = [f.strip().rsplit(" ", 1) for f in fields.split(";") if f.strip()]
        structs[name] = [(ctype, fname) for ctype, fname in items]
    funcs: dict[str, Function] = {}
    comment = ""
    for line in text.splitlines():
        found = re.match(r"/\* (.*) \*/$", line)
        if found:
            comment = found.group(1)
            continue
        found = re.match(r"int32_t rm_archgeom_(\w+)\((.*)\);$", line)
        if not found or found.group(1) in NOT_COMPUTING:
            continue
        name, params = found.group(1), found.group(2)
        if name.endswith("_f32"):
            funcs[name[: -len("_f32")]].f32 = True
            continue
        funcs[name] = Function(name, comment, params)
    return structs, list(funcs.values())


def parse_uncertain(text: str) -> dict[str, tuple[list[str], list[str]]]:
    """Return name -> (input names, output names) for each propagate export of the header."""
    found: dict[str, tuple[list[str], list[str]]] = {}
    comment = ""
    for line in text.splitlines():
        note = re.match(r"/\* .*inputs: ([\w, ]+); outputs: ([\w, ]+) \*/$", line)
        if note:
            comment = line
            found["?"] = (note.group(1).split(", "), note.group(2).split(", "))
            continue
        export = re.match(r"int32_t rm_arch_geom_(\w+)_propagate\(", line)
        if export and comment and "?" in found:
            found[export.group(1)] = found.pop("?")
            comment = ""
    found.pop("?", None)
    return found


def quote_all(items: list[str]) -> str:
    """Return the items as quoted C strings joined by commas."""
    return ", ".join(f'"{item}"' for item in items)


def unc_thunk(name: str, nin: int, nout: int) -> str:
    """Return the C thunk that calls the propagate exports of one function."""
    lines = [
        f"static int32_t rm_mex_u_{name}(int single, const double *v, const double *s,",
        "    double *val, double *sd, int32_t *note, double *grad,",
        "    rm_archgeom_error_detail *detail)",
        "{",
        "    int32_t code = 0;",
    ]
    for single in (True, False):
        suffix = "_f32" if single else ""
        ctype = "float" if single else "double"
        lines += [
            "    if (single) {" if single else "    else {",
            f"        rm_measured{suffix} in[{nin}];",
            f"        rm_measured_out{suffix} o[{nout}];",
            f"        {ctype} g[{nin * nout}];",
            f"        for (size_t i = 0; i < {nin}U; i++) {{",
            f"            in[i].value = ({ctype})v[i];",
            f"            in[i].std_dev = ({ctype})s[i];",
            "        }",
            f"        code = rm_arch_geom_{name}_propagate{suffix}(in, NULL, o, g, detail);",
            "        if (code == 0) {",
            f"            for (size_t k = 0; k < {nout}U; k++) {{",
            "                val[k] = (double)o[k].value;",
            "                sd[k] = (double)o[k].std_dev;",
            "                note[k] = o[k].note;",
            "            }",
            f"            for (size_t k = 0; k < {nin * nout}U; k++) {{",
            "                grad[k] = (double)g[k];",
            "            }",
            "        }",
            "    }",
        ]
    lines += ["    return code;", "}"]
    return "\n".join(lines) + "\n"


def split_params(params: str) -> tuple[list[str], str] | None:
    """Split into (inputs, out_type) or None when a slice, buffer or struct is input."""
    inputs = []
    out_type = None
    for param in params.split(", "):
        ctype, pname = param.rsplit(" ", 1)
        if pname.startswith("*"):
            ctype, pname = ctype + " *", pname[1:]
        if pname == "detail":
            continue
        if pname == "out":
            out_type = ctype.replace(" *", "")
        elif ctype == "double":
            inputs.append(pname)
        else:
            return None
    if out_type is None:
        return None
    return inputs, out_type


def unit_of(name: str) -> str:
    """Return the unit text of an input, from its name."""
    if any(word in name for word in ANGLE_WORDS):
        return "radians"
    if name == "columns":
        return "integer count"
    if name == "fraction":
        return "dimensionless"
    if any(word in name for word in SLOPE_WORDS):
        return "rise per run"
    if name in AREA_NAMES:
        return "squared length units"
    return "length units"


def thunk(
    func: Function,
    inputs: list[str],
    out_type: str,
    structs: Structs,
    bits: int,
) -> str:
    """Return the C thunk of one function, for 64 (double) or 32 (float) bits."""
    ctype = "double" if bits == 64 else "float"
    suffix = "" if bits == 64 else "_f32"
    name = func.name
    values = [f"((const {ctype} *)in[{i}])[0]" for i in range(len(inputs))]
    setup = ""
    if name == "roof_areas":
        values[0] = f"({values[0]} == 0 ? 0 : {values[0]} == 1 ? 1 : -1)"
    if name in STRUCT_INPUTS:
        start, itype = STRUCT_INPUTS[name]
        count = len(structs[itype])
        members = ", ".join(values[start : start + count])
        setup = f"    const {itype}{suffix} input = {{{members}}};\n"
        values[start : start + count] = ["&input"]
    if name in SHAPES:
        values[0] = f"(const {ctype} *)in[0]"
        if name in ("polygon_props", "polygon_volume_under_plane"):
            values.insert(1, "len[0] / 2U")
        elif name == "polygon_with_holes_props":
            values = [
                values[0],
                "len[0] / 2U",
                f"(const {ctype} *const *)in[1]",
                "(const size_t *)in[2]",
                "len[1]",
            ]
        elif name == "grid_volume":
            values[1] = f"(size_t){values[1]}"
            values.insert(1, "len[0]")
        else:
            values[1] = f"(const {ctype} *)in[1]"
    args = "".join(f"{value}, " for value in values)
    head = (
        f"static int32_t rm_mex_{name}_{bits}(const void *const *in, const size_t *len,\n"
        f"    {ctype} *out, "
        f"    rm_archgeom_error_detail *detail)\n{{\n"
    )
    head += setup + "    (void)len;\n"
    fields = structs.get(out_type)
    if fields is None:
        call = f"    return rm_archgeom_{name}{suffix}({args}out, detail);\n}}\n"
        return head + call
    rtype = out_type + suffix if out_type + suffix in structs else out_type
    body = f"    {rtype} r;\n"
    body += f"    const int32_t code = rm_archgeom_{name}{suffix}({args}&r, detail);\n"
    body += "    if (code == 0) {\n"
    for i, (field_type, fname) in enumerate(structs[rtype]):
        cast = "" if field_type == ctype else f"({ctype})"
        body += f"        out[{i}] = {cast}r.{fname};\n"
    return head + body + "    }\n    return code;\n}\n"


def build_table(
    structs: Structs, bound: Bound, unc: dict[str, tuple[list[str], list[str]]]
) -> str:
    """Return the text of the gateway table header."""
    lines = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_ARCHGEOM_MEX_TABLE_H",
        "#define RICEMATH_ARCHGEOM_MEX_TABLE_H",
        "#include <stddef.h>",
        "#include <stdint.h>",
        "typedef int32_t (*rm_mex_thunk64)(const void *const *in, const size_t *len, double *out,",
        "    rm_archgeom_error_detail *detail);",
        "typedef int32_t (*rm_mex_thunk32)(const void *const *in, const size_t *len, float *out,",
        "    rm_archgeom_error_detail *detail);",
        "typedef int32_t (*rm_mex_unc)(int single, const double *v, const double *s, double *val,",
        "    double *sd, int32_t *note, double *grad, rm_archgeom_error_detail *detail);",
        "typedef struct {",
        "    const char *name;",
        "    size_t nargs;",
        "    size_t nout;",
        "    int is_struct;",
        "    int shape;",
        "    const char *const *fields;",
        "    rm_mex_thunk64 call64;",
        "    rm_mex_thunk32 call32;",
        "    rm_mex_unc unc;",
        "    const char *const *in_names;",
        "    const char *const *out_names;",
        "    size_t nin_u;",
        "    size_t nout_u;",
        "} rm_mex_entry;",
        "",
    ]
    rows = []
    for func, inputs, out_type in bound:
        fields = structs.get(out_type)
        name = func.name
        if name in BUFFERS or name in POLYGON_TOOLS:
            blank = "NULL, NULL, NULL, NULL, NULL, NULL, 0, 0"
            rows.append(f'    {{"{name}", {len(inputs)}, 1, 0, 0, {blank}}},')
            continue
        if fields is not None:
            names = ", ".join(f'"{fname}"' for _, fname in fields)
            lines.append(
                f"static const char *const rm_mex_fields_{name}[] = {{{names}}};"
            )
        lines.append(thunk(func, inputs, out_type, structs, 64))
        lines.append(thunk(func, inputs, out_type, structs, 32))
        nout = len(fields) if fields is not None else 1
        tail = "NULL, NULL, NULL, 0, 0"
        if name in unc:
            ins, outs = unc[name]
            names = [f for _, f in fields] if fields is not None else outs
            same_in = ins == inputs or name in ARRAY_INPUT_FORMS
            if not same_in or [o for o in names if o in outs] != outs:
                sys.exit(f"uncertain header disagrees with the plain call of {name}")
            lines.extend(
                (
                    f"static const char *const rm_mex_in_{name}[] = {{{quote_all(ins)}}};",
                    f"static const char *const rm_mex_out_{name}[] = {{{quote_all(outs)}}};",
                )
            )
            lines.append(unc_thunk(name, len(ins), len(outs)))
            tail = f"rm_mex_u_{name}, rm_mex_in_{name}, rm_mex_out_{name}, {len(ins)}, {len(outs)}"
        fref = f"rm_mex_fields_{name}" if fields is not None else "NULL"
        flag = 1 if fields is not None else 0
        shape = list(SHAPES).index(name) + 1 if name in SHAPES else 0
        rows.append(
            f'    {{"{name}", {len(inputs)}, {nout}, {flag}, {shape}, {fref}, '
            f"rm_mex_{name}_64, rm_mex_{name}_32, {tail}}},"
        )
    lines.append("static const rm_mex_entry rm_mex_table[] = {")
    lines.extend(rows)
    lines.append("};")
    lines.append(f"#define RM_MEX_TABLE_LEN {len(rows)}U")
    lines.append("#endif")
    return "\n".join(lines) + "\n"


def build_wrapper(
    structs: Structs, func: Function, inputs: list[str], out_type: str
) -> str:
    """Return the text of one wrapper .m file."""
    name = func.name
    fields = structs.get(out_type)
    arglist = ", ".join(inputs)
    call_args = "".join(", " + arg for arg in inputs)
    lines = [
        f"function [result, err] = {name}({arglist})",
        f"%{name.upper()}  {func.comment}",
        "%",
        f"%   result = ricemath.archgeom.{name}({arglist})",
        "%",
        "%   Inputs: real arrays; scalars broadcast; a single input gives a single result.",
    ]
    if name in POLYGON_TOOLS:
        lines[-1] = "%   Inputs: real vectors of interleaved x,y pairs;"
        lines.append("%   distance and miter_limit are scalars.")
        lines.append("%   line_start and line_end hold two numbers each;")
        lines.append("%   double and single must not mix.")
        lines.append("%   Output: a row of interleaved x,y pairs;")
        lines.append(
            "%   polygon_triangulate gives a T-by-3 matrix of 1-based vertex indices,"
        )
        lines.append("%   one row per triangle.")
    elif name in SHAPES:
        lines[-1] = (
            "%   Inputs: real vectors of interleaved x,y pairs or row-major heights."
        )
        lines.append(
            "%   Slice calls return one result; other numeric inputs must be scalars."
        )
        if name == "polygon_with_holes_props":
            lines.append(
                "%   holes is a cell vector of coordinate vectors (0 to 64 rings)."
            )
        if name == "truncated_prism_volume":
            lines.append("%   vertices has six numbers; heights has three numbers.")
    lines += [f"%     {arg}  {unit_of(arg)}" for arg in inputs]
    if name in UNCERTAIN_NAMES:
        lines.extend(
            (
                "%   Any scalar input may be a struct with the fields value and std_dev;",
                "%   the result is then a struct with value, std_dev, gradient, unavailable.",
            )
        )
    if name in POLYGON_TOOLS:
        pass
    elif fields is None:
        lines.append(
            "%   Output: scalar result."
            if name in SHAPES
            else "%   Output: result has the shape of the broadcast inputs."
        )
    else:
        names = ", ".join(fname for _, fname in fields)
        lines.append(f"%   Output: struct result with the fields {names}.")
        lines.append(
            "%   Each field is scalar."
            if name in SHAPES
            else "%   Each field has the shape of the broadcast inputs."
        )
    lines += [
        "%   Errors: ricemath:archgeom:invalid_input, ricemath:archgeom:not_finite,",
        "%   ricemath:archgeom:size (inputs of different sizes).",
        "%",
        "%   Generated by tools/matlab/gen_mex.py; do not edit by hand.",
        f"%   {COPYRIGHT}",
        f"    [result, err] = ricemath_archgeom_call(nargout, '{name}'{call_args});",
        "end",
    ]
    return "\n".join(lines) + "\n"


def version_wrapper() -> str:
    """Return the text of the version wrapper."""
    lines = [
        "function result = version()",
        "%VERSION  The version text of the C library.",
        "%",
        "%   result = ricemath.archgeom.version()",
        "%",
        "%   Output: result is the crate version, a character vector.",
        "%",
        "%   Generated by tools/matlab/gen_mex.py; do not edit by hand.",
        f"%   {COPYRIGHT}",
        "    result = ricemath_archgeom_mex('version');",
        "end",
    ]
    return "\n".join(lines) + "\n"


def collect() -> tuple[dict[Path, str], list[str], list[str]]:
    """Return (files, bound, skipped); files maps a path to its text."""
    structs, funcs = parse(HEADER.read_text(encoding="utf-8"))
    bound, skipped = [], []
    for func in funcs:
        split = split_params(func.params.replace("int32_t kind", "double kind"))
        if func.name in POLYGON_TOOLS:
            split = (POLYGON_TOOLS[func.name], "double")
        elif func.name in BUFFERS:
            split = (BUFFERS[func.name], "double")
        elif func.name in SHAPES:
            split = SHAPES[func.name]
        elif func.name in STRUCT_INPUTS:
            _, itype = STRUCT_INPUTS[func.name]
            params = func.params.replace(f"const {itype} *", "")
            pname = (
                "limits" if func.name in ("stair_check", "stair_design") else "overhang"
            )
            params = params.replace(
                pname, ", ".join(f"double {f}" for _, f in structs[itype])
            )
            split = split_params(params)
        if split is None or not func.f32:
            skipped.append(func.name)
        else:
            bound.append((func, split[0], split[1]))
    unc = parse_uncertain(UNCERTAIN_HEADER.read_text(encoding="utf-8"))
    UNCERTAIN_NAMES.update(unc)
    files = {OUT / "ricemath_archgeom_mex_table.h": build_table(structs, bound, unc)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    files[WRAP / "version.m"] = version_wrapper()
    for func, inputs, out_type in bound:
        files[WRAP / f"{func.name}.m"] = build_wrapper(structs, func, inputs, out_type)
    return files, [b[0].name for b in bound], skipped


def check(files: dict[Path, str]) -> int:
    """Print a diff for each changed, missing or stale file; return the fault count."""
    faults = 0
    for path, text in sorted(files.items()):
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old != text:
            faults += 1
            name = str(path.relative_to(ROOT))
            diff = difflib.unified_diff(
                old.splitlines(),
                text.splitlines(),
                name,
                name + " (generated)",
                lineterm="",
            )
            print("\n".join(diff))
    for path in sorted(WRAP.glob("*.m")) if WRAP.exists() else []:
        if path not in files:
            faults += 1
            print(f"stale file: {path.relative_to(ROOT)}")
    return faults


def main(argv: list[str]) -> int:
    """Entry point."""
    files, bound, skipped = collect()
    if "--list" in argv:
        print("\n".join(bound))
    elif "--list-skipped" in argv:
        sys.stdout.write("".join(name + "\n" for name in skipped))
    elif "--check" in argv:
        if check(files):
            print("matlab/generated/ differs: run python3 -I tools/matlab/gen_mex.py")
            return 1
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        for path in WRAP.glob("*.m"):
            if path not in files:
                path.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
