"""Make README.md and the example block of tests/doc_examples.rs (worker tool for this row).

Usage: gen_readme.py [outputs.txt]. Without outputs, the README examples print "(run the test)".
The printed results are never typed: the test `readme_examples_print` gives them.
"""
import importlib.util
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-arch-geom/blob/main/"
_SPEC = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
check_pages = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(check_pages)

FU = "use ricemath_arch_geom::Float;"
PI4 = "core::f64::consts::FRAC_PI_4"
SQ = "[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]]"
LIM = ("StairLimits { riser_min: 100.0, riser_max: 180.0, tread_min: 250.0, tread_max: 350.0, "
       "step_sum_min: 600.0, step_sum_max: 650.0 }")
# name -> (imports, code before the result, expression)
EX = {
    "pitch_angle": ("pitch::pitch_angle", "", "pitch_angle(6.0_f64, 12.0)"),
    "pitch_from_angle": ("pitch::pitch_from_angle", "", "pitch_from_angle(0.5_f64)"),
    "slope_factor": ("pitch::slope_factor", "", "slope_factor(0.75_f64)"),
    "rafter_length": ("pitch::rafter_length", "", "rafter_length(12.0_f64, 0.5)"),
    "stair_layout": ("stair::stair_layout", "", "stair_layout(2800.0_f64, 175.0, 280.0)"),
    "stair_check": ("stair::{StairLimits, stair_check}", f"let limits = {LIM};\n",
                    "stair_check(175.0_f64, 280.0, &limits)"),
    "StairCheck::all_ok": ("stair::StairCheck",
                           "let check = StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: false };\n",
                           "check.all_ok()"),
    "spiral_stair_layout": ("stair::spiral_stair_layout", "",
                            "spiral_stair_layout(2800.0_f64, 175.0, core::f64::consts::TAU, 1000.0)"),
    "ramp_layout": ("ramp::ramp_layout", "", "ramp_layout(900.0_f64, 0.08, 300.0, 1500.0)"),
    "ramp_check": ("ramp::ramp_check", "", "ramp_check(300.0_f64, 3000.0, 0.1, 400.0)"),
    "RampCheck::all_ok": ("ramp::RampCheck", "let check = RampCheck { slope_ok: true, rise_ok: false };\n",
                          "check.all_ok()"),
    "curved_ramp_slopes": ("ramp::curved_ramp_slopes", "",
                           "curved_ramp_slopes(600.0_f64, core::f64::consts::FRAC_PI_2, 5000.0, 1200.0)"),
    "resultant_slope": ("ramp::resultant_slope", "", "resultant_slope(0.05_f64, 0.02)"),
    "polygon_props": ("polygon::polygon_props", f"let room = {SQ};\n", "polygon_props(&room)"),
    "polygon_volume_under_plane": ("polygon::polygon_volume_under_plane", f"let room = {SQ};\n",
                                   "polygon_volume_under_plane(&room, 1.0, 0.1, 0.0)"),
    "polygon_with_holes_props": ("polygon::polygon_with_holes_props",
                                 f"let outer = {SQ};\n"
                                 "let hole: &[[f64; 2]] = &[[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];\n",
                                 "polygon_with_holes_props(&outer, &[hole])"),
    "grid_volume": ("volume::grid_volume", "",
                    "grid_volume(&[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 1.0, 1.0, 0.0)"),
    "truncated_prism_volume": ("volume::truncated_prism_volume", "",
                               "truncated_prism_volume(&[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]], [1.0, 2.0, 3.0])"),
    "prismoidal_volume": ("volume::prismoidal_volume", "", "prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0)"),
    "average_end_area_volume": ("volume::average_end_area_volume", "",
                                "average_end_area_volume(10.0_f64, 16.0, 20.0)"),
    "frustum_volume": ("volume::frustum_volume", "", "frustum_volume(16.0_f64, 4.0, 3.0)"),
    "cone_frustum_volume": ("volume::cone_frustum_volume", "", "cone_frustum_volume(2.0_f64, 0.0, 6.0)"),
    "spherical_cap_volume": ("volume::spherical_cap_volume", "", "spherical_cap_volume(1.0_f64, 1.0)"),
    "hip_valley": ("roof::hip_valley", "", "hip_valley(3.0_f64, 0.5, 0.5)"),
    "hip_valley_at_corner": ("roof::hip_valley_at_corner", "",
                             "hip_valley_at_corner(3.0_f64, 0.5, 0.5, core::f64::consts::FRAC_PI_2)"),
    "roof_surface_area": ("roof::roof_surface_area", "", "roof_surface_area(12.0_f64, 0.75)"),
    "gable_end_area": ("roof::gable_end_area", "", "gable_end_area(8.0_f64, 0.5)"),
    "shadow_angles": ("shade::shadow_angles", "", f"shadow_angles({PI4}, 0.0, 0.0)"),
    "overhang_shade": ("shade::overhang_shade", "", f"overhang_shade(1.0_f64, 0.0, 2.0, {PI4})"),
    "overhang_projection": ("shade::overhang_projection", "", f"overhang_projection(0.0_f64, 2.0, {PI4}, 0.5)"),
    "fin_shade": ("shade::fin_shade", "", f"fin_shade(1.0_f64, 0.0, 2.0, -{PI4})"),
    "finite_overhang_shade": ("shade::{FiniteOverhang, finite_overhang_shade}",
                              "let overhang = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.5, right: 0.5 };\n",
                              f"finite_overhang_shade(&overhang, 2.0, 2.0, {PI4}, 0.0)"),
    "arc_from_chord_rise": ("arc::arc_from_chord_rise", "", "arc_from_chord_rise(2.0_f64, 1.0)"),
    "arc_from_radius_angle": ("arc::arc_from_radius_angle", "",
                              "arc_from_radius_angle(1.0_f64, core::f64::consts::PI)"),
    "Float::from_f64": (None, "", "<f32 as Float>::from_f64(0.1)"),
    "Float::from_u32": (None, "", "<f64 as Float>::from_u32(7)"),
    "Float::to_f64": (None, "", "Float::to_f64(0.5_f32)"),
    "Float::abs": (None, "", "Float::abs(-2.5_f64)"),
    "Float::min": (None, "", "Float::min(2.0_f64, 3.0)"),
    "Float::max": (None, "", "Float::max(2.0_f64, 3.0)"),
    "Float::sqrt": (None, "", "Float::sqrt(2.0_f64)"),
    "Float::hypot": (None, "", "Float::hypot(3.0_f64, 4.0)"),
    "Float::sin": (None, "", "Float::sin(core::f64::consts::FRAC_PI_2)"),
    "Float::cos": (None, "", "Float::cos(0.0_f64)"),
    "Float::tan": (None, "", f"Float::tan({PI4})"),
    "Float::atan": (None, "", "Float::atan(1.0_f64)"),
    "Float::atan2": (None, "", "Float::atan2(1.0_f64, 1.0)"),
    "Float::floor": (None, "", "Float::floor(2.7_f64)"),
    "Float::ceil": (None, "", "Float::ceil(2.1_f64)"),
    "Float::to_count": (None, "", "Float::to_count(12.0_f64)"),
    "Float::is_nan": (None, "", "Float::is_nan(f64::NAN)"),
    "Float::is_finite": (None, "", "Float::is_finite(f64::INFINITY)"),
}
QUICK = {
    "Get a result": ("pitch::{pitch_angle, rafter_length}",
                     "let angle = pitch_angle(6.0_f64, 12.0);\nlet rafter = rafter_length(12.0_f64, 0.5);\n",
                     '(angle.map(f64::to_degrees), rafter)'),
    "Show an error": ("pitch::rafter_length", "", "rafter_length(0.0_f64, 0.5)"),
}


def render(imports: str | None, pre: str, expr: str, main: bool) -> str:
    use = FU if imports is None else f"use ricemath_arch_geom::{imports};"
    lines = [use, ""] if main else [use]
    body = pre.rstrip("\n").splitlines()
    body += [f"let result = {expr};", 'println!("{result:?}");']
    if main:
        return "\n".join(["use ricemath_arch_geom::" + imports + ";" if imports else FU, "",
                          "fn main() {"] + ["    " + b for b in body] + ["}"])
    return "\n".join(lines + body)


def test_fn(ident: str, imports: str | None, pre: str, expr: str) -> str:
    use = FU if imports is None else f"use ricemath_arch_geom::{imports};"
    body = "\n".join("    " + b for b in [use] + pre.rstrip("\n").splitlines())
    return (f"fn ex_{ident}() -> String {{\n{body}\n    let result = {expr};\n"
            '    format!("{result:?}")\n}\n')


def sections(text):
    out = []
    for m in re.finditer(r"^## (.*)$", text, re.M):
        out.append(m)
    return out


def parse_catalog():
    text = (ROOT / "docs/pages/functions.md").read_text()
    items = []
    for name, block in check_pages.sections(text):
        fields = {}
        for label in ("In plain words", "Inputs", "Result", "It fails when", "Method"):
            m = re.search(rf"\*\*{re.escape(label)}:\*\*[ \t]*(.*?)(?=\n\s*\n\*\*|\n\s*\n##|\Z)", block, re.S)
            fields[label] = " ".join(m[1].split()) if m else ""
        items.append((name, fields))
    return items


def signatures():
    sig, structs = {}, {}
    for path in (ROOT / "src").glob("*.rs"):
        t = path.read_text()
        for m in re.finditer(r"^(pub fn \w+[^{]*?)\s*\{", t, re.M):
            s = " ".join(m[1].split()).replace("( ", "(").replace(", )", ")").replace(",)", ")")
            name = re.match(r"pub fn (\w+)", s)[1]
            sig[name] = (path.stem, s)
        if path.stem == "stair":
            m = re.search(r"pub fn all_ok\(&self\) -> bool", t)
            sig["StairCheck::all_ok"] = ("stair", "pub fn all_ok(&self) -> bool")
        if path.stem == "ramp":
            sig["RampCheck::all_ok"] = ("ramp", "pub fn all_ok(&self) -> bool")
        for m in re.finditer(r"^pub struct (\w+)[^{]*\{(.*?)^\}", t, re.M | re.S):
            fields = []
            for fm in re.finditer(r"((?:\s*///[^\n]*\n)+)\s*pub (\w+): ([^,\n]+),", m[2]):
                doc = re.findall(r"///\s*(.*)", fm[1])[0]
                fields.append((fm[2], fm[3].strip(), doc.strip()))
            structs[m[1]] = fields
    for m in re.finditer(r"^    fn (\w+)\(([^)]*)\)(?: -> ([^;]+))?;", (ROOT / "src/float.rs").read_text(), re.M):
        ret = f" -> {m[3]}" if m[3] else ""
        sig["Float::" + m[1]] = ("float", f"fn {m[1]}({m[2]}){ret};")
    return sig, structs


def table(inputs: str, sig: str):
    params = {}
    inner = re.search(r"\((.*)\)", sig.split(" -> ")[0])
    for part in re.split(r",\s*(?![^<\[]*[>\]])", inner[1]) if inner else []:
        if ":" in part:
            n, ty = part.split(":", 1)
            params[n.strip()] = ty.strip()
        elif part.strip():
            params["self"] = "Self"
    rows = []
    for item in re.split(r";\s+(?=`)", inputs.rstrip(".")):
        m = re.match(r"`(\w+)`\s*\(([^)]*)\)(?:,\s*)?(.*)", item)
        if not m:
            return None
        name, unit, rest = m[1], m[2], m[3]
        meaning, _, limits = rest.partition(", ")
        if not limits:
            meaning, limits = rest, "none stated"
        rows.append(f"| `{name}` | `{params.get(name, 'Self')}` | {unit} | {meaning} | {limits} |")
    return "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n" + "\n".join(rows)


def link_abs(text: str) -> str:
    return re.sub(r"\]\((?!https?:|#)([^)]*)\)", lambda m: f"]({BASE}{m[1]})", text)


def main():
    outputs = {}
    if len(sys.argv) > 1:
        for line in Path(sys.argv[1]).read_text().splitlines():
            key, _, val = line.partition("|")
            outputs[key] = val
    items = parse_catalog()
    sigs, structs = signatures()
    old = subprocess.run(["git", "show", "efb62560:README.md"], cwd=ROOT, capture_output=True, text=True).stdout
    old_rows = {}
    for m in re.finditer(r"^\| `(\w+)` \| (.*?) \| (.*?) \| (.*?) \|$", old, re.M):
        old_rows[m[1]] = (m[2], m[3], m[4])
    used = set()
    gen_tests, entries = [], []
    texts = {}

    def example(key, ident, imports, pre, expr, main_):
        code = render(imports, pre, expr, main_)
        out = outputs.get(ident, "(run the test)")
        gen_tests.append(test_fn(ident, imports, pre, expr))
        entries.append((key, ident, code))
        return f"```rust\n{code}\n```\n\nPrinted result:\n\n```text\n{out}\n```"

    secs = []
    for name, f in items:
        sg = sigs.get(name)
        if sg is None:
            raise SystemExit(f"no signature for {name}")
        mod, sig = sg
        ident = name.replace("::", "_").lower()
        out = [f"### `{name}`", "", f"- **In plain words:** {f['In plain words']}"]
        out[-1] = f"**In plain words:** {f['In plain words']}"
        out = [f"### `{name}`", "", out[-1], ""]
        callsig = sig.rstrip()
        if mod != "float":
            where = "also at the crate root" if name in ROOT_FN else "module path only"
            callsig = f"// ricemath_arch_geom::{mod} ({where})\n" + callsig
        out += ["- **Call:**", "", "```rust", callsig, "```", ""]
        tb = table(f["Inputs"], sig)
        out += ["- **Inputs:**", ""]
        out += [tb, ""] if tb else [f["Inputs"], ""]
        res = f["Result"]
        ret = sig.split(" -> ")[1] if " -> " in sig else "()"
        out += ["- **Result:**", "", f"Type `{ret.rstrip(';')}`. {res}", ""]
        for sname, fields in structs.items():
            if sname in ret.replace("<", " ").replace(",", " ").replace(">", " ").split() or (
                    sname in sig and sname not in used and sname != "Self"):
                if sname in used or not fields:
                    continue
                used.add(sname)
                out += [f"Fields of `{sname}`:", ""]
                out += [f"- `{n}` (`{t}`): {d}" for n, t, d in fields] + [""]
        out += ["- **Errors:**", "", f"{f['It fails when']}"]
        if not f["It fails when"].startswith("Never"):
            out += ["", "To correct it, change the input that the error names (`name` in `Error::InvalidInput`), "
                    "or use smaller values or `f64` for `Error::NotFinite`."]
        out += [""]
        imports, pre, expr = EX[name]
        out += ["- **Example:**", "", example(f"`{name}`", ident, imports, pre, expr, False), ""]
        out += ["- **Method:** " + (f["Method"] or "Gives the stated result."), ""]
        secs.append("\n".join(out))
        texts[name] = f
    # quick start
    quick = []
    for key, (imports, pre, expr) in QUICK.items():
        ident = "quick_" + key.split()[-1]
        quick.append(f"### {key}\n\n" + example(key, ident, imports, pre, expr, True) + "\n")

    index = ["| Function | Returns | Main inputs | Note |", "|---|---|---|---|"]
    for name, f in items:
        if name.startswith("Float::"):
            continue
        anchor = name.lower().replace("::", "")
        r = old_rows.get(name)
        if r:
            index.append(f"| [`{name}`](#{anchor}) | {r[0]} | {r[1]} | {r[2]} |")
        else:
            first = f["In plain words"].split(". ")[0].rstrip(".")
            index.append(f"| [`{name}`](#{anchor}) | see the section | see the section | {first} |")
    floats = ", ".join(f"[`{n}`](#{n.lower().replace('::', '')})" for n, _ in items if n.startswith("Float::"))

    changelog = (ROOT / "CHANGELOG.md").read_text()
    notes = []
    for m in re.finditer(r"^## (Rust [^\n]*)\n(.*?)(?=^## |\Z)", changelog, re.M | re.S):
        notes.append(f"### {m[1]}\n\n" + link_abs(m[2].strip()) + "\n")
    guide = re.search(r"## What you can calculate\n(.*?)\n## Functions", old, re.S)[1]
    plain = re.search(r"## In plain words\n\n(.*?)\n\n## ", (ROOT / "docs/pages/functions.md").read_text(), re.S)[1]
    acc = re.search(r"## Accuracy and validation\n\n(.*?)\n## Other languages", old, re.S)[1]
    page = f"""# ricemath-arch-geom

{check_pages.LANGUAGES}

{plain}

This crate calculates the geometry of buildings: roof pitch and rafter length, stair and ramp
layouts, polygon area, volumes, sun shadow angles and circular arcs. It is for engineers,
architects and scientists who write Rust. The polygon functions use the shoelace formula, and the
volume functions use the prismoidal and frustum formulas. The crate is pure geometry. It holds no
limit, factor, table or clause of a building code or a design standard.

- Works with `f32` and `f64`.
- `no_std`: the `std` feature is optional.
- No allocation and no unsafe code.
- One dependency (`libm`), so results have the same bits on every platform.
- No fixed unit: give all lengths in one unit.

A check compares with the limits that you give. Check every result that a design depends on.

## Install

Run this command in your project:

```sh
cargo add ricemath-arch-geom
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-arch-geom = "0.1"
```

- The crate is on crates.io. Release 0.1.0 is from 2026-12-07 and release 0.1.1 is from 2026-12-08.
- The minimum Rust version is 1.85.
- The crate works on every platform that Rust supports, because it is pure Rust.
- For `no_std`, turn off the default feature `std`:
  `ricemath-arch-geom = {{ version = "0.1", default-features = false }}`.
- The import name is `ricemath_arch_geom`. Write `use ricemath_arch_geom::pitch_angle;` for example.

## Quick start

The first program calculates a roof pitch angle and a rafter length. The second program shows an error.

{chr(10).join(quick)}
## What you can calculate

{link_abs(guide.strip())}

## Functions

The crate has no fixed unit. Give every length in one unit, written `L` below. Areas are `L^2`
and volumes are `L^3`. Angles are in radians (`rad`). A pitch or slope is the ratio rise / run (no
unit). Every geometry function returns `Result<_, Error>`. The index names the value inside `Ok`.
The geometry functions are in the modules `arc`, `pitch`, `polygon`, `ramp`, `roof`, `shade`,
`stair` and `volume`. The crate root also exports 24 of them and the result structs.
The root exports the `Error` type, the sealed `Float` trait and the `VERSION` string.

{chr(10).join(index)}

The `Float` methods are in the last sections: {floats}.

{chr(10).join(secs)}
## Errors

`Error::InvalidInput {{ name, reason }}` means that an input is NaN, infinite or out of its range.
The crate checks the inputs first. `name` is the first input that fails. For a polygon outline,
`name` is `"vertices"` (fewer than 3 vertices, a value that is not finite, or zero area). A stair
or ramp count above 2^24 gives `"max_riser"` or `"max_run_rise"`. `Error::NotFinite` means that
the inputs are valid but a result overflows the type. `Error` is `#[non_exhaustive]`. The crate
does not find a self-crossing polygon.

## Number types

Each function takes `f32` or `f64` through the sealed `Float` trait. Only these two types
implement it. This example uses both and shows both kinds of error:

```rust
use ricemath_arch_geom::{{Error, rafter_length, slope_factor}};

let bad = rafter_length(0.0_f64, 0.5);
assert!(matches!(bad, Err(Error::InvalidInput {{ name: "run", .. }})));
assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
let factor = slope_factor(0.75_f32).unwrap();
assert!((factor - 1.25).abs() <= 2.0 * f32::EPSILON);
```

All transcendental math goes through `libm`, so results are bit-identical on every platform.

## Accuracy

The crate was compared with an independent calculation at 60 digits (the Python library mpmath).
A second, coarse comparison used numpy in 64-bit floats, and property tests checked rules that
must always hold.

- [`docs/validation-report.json`]({BASE}docs/validation-report.json) covers 24 functions with 731 `f64`
  and 703 `f32` test cases.
- The largest error against the 60-digit calculation is 15.01 (`f64`) and 17.63 (`f32`), both for
  `shadow_angles`. For the other functions it is at most 1.582. The unit is `EPSILON * scale` of
  each test case.
- These values are maxima over the test cases, not bounds for every input. Counts and flags are
  exact.

## Sources

The methods are textbook geometry and trigonometry. They are: the shoelace formula for polygons,
the prismoidal, frustum and cap formulas for volumes, the inverse tangent for pitch, plane
equations for hips and valleys, and the chord and rise relation for arcs. The Rust code was
written new from this mathematics. No text of a book or a program was read or copied.
The libraries mpmath and numpy gave reference values only. Their source was not read.
No limit, factor or clause of a building code is in this crate.
[PROVENANCE.md]({BASE}PROVENANCE.md) gives the details and the table of cited sources.
The file [NOTICE]({BASE}NOTICE) names the third-party material.

## Release notes

{chr(10).join(notes)}
The full list of changes is in [CHANGELOG.md]({BASE}CHANGELOG.md).

## Help

If something is wrong or unclear, open an issue at
[the issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

{check_pages.FOOTER}
"""
    (ROOT / "README.md").write_text(page)

    # tests region
    tp = ROOT / "tests/doc_examples.rs"
    src = tp.read_text()
    head = src.split("// BEGIN GENERATED", 1)[0].rstrip("\n") + "\n\n"
    gen = ["// BEGIN GENERATED by docs/worker-notes/gen_readme.py: README examples (code text and function).\n"]
    gen += [t + "\n" for t in gen_tests]
    gen.append("type Example = (&'static str, &'static str, &'static str, fn() -> String);\nconst README_EXAMPLES: &[Example] = &[\n")
    for key, ident, code in entries:
        gen.append(f'    ({key!r}, "{ident}", r#"{code}"#, ex_{ident}),\n'.replace("'", '"', 2) if False else
                   f'    ("{key}", "{ident}", r#"{code}"#, ex_{ident}),\n')
    gen.append("];\n// END GENERATED\n")
    tp.write_text(head + "".join(gen))


ROOT_FN = {"pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length", "stair_layout", "stair_check",
           "ramp_layout", "ramp_check", "polygon_props", "polygon_volume_under_plane", "prismoidal_volume",
           "average_end_area_volume", "frustum_volume", "cone_frustum_volume", "spherical_cap_volume",
           "hip_valley", "roof_surface_area", "gable_end_area", "shadow_angles", "overhang_shade",
           "overhang_projection", "fin_shade", "arc_from_chord_rise", "arc_from_radius_angle"}

if __name__ == "__main__":
    main()
