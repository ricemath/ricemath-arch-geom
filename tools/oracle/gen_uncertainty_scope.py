"""Write docs/uncertainty-scope.md for public functions accepting uncertain numbers.

Describe input limits and each seam (formula, clamp, count or regime change), with its step and
slopes on both sides, calculated with mpmath at 50 digits.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
The script reads the names of the public functions from src/ and stops if one is not classified.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

    from mpmath.ctx_mp_python import _mpf

import mpmath
from mpmath import mp

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
RULE_FRACTION = mp.mpf("0.01")  # corner when the step is at most 1 % of the typical std_dev
TYPICAL = mp.mpf("0.01")  # typical std_dev: 1 % of the value that the function returns


def out(reason: str) -> tuple[str, str]:
    """Classify a function outside the scope, with a reason."""
    return ("out", reason)


def ins(limits: str) -> tuple[str, str]:
    """Classify a function in scope, with its input limits."""
    return ("in", limits)


ARR = "takes arrays or slices of numbers"
BATCH = "batch function: works on arrays"
FLAG = "returns pass or fail flags, not numbers"
REC = "returns a record of many results; each part has its own form for uncertain numbers"
HELP = "helper, not a calculation on real numbers"

FUNCS = {
    "pitch_angle": ins("rise >= 0, run > 0, finite"),
    "pitch_from_angle": ins("0 <= angle < pi/2"),
    "slope_factor": ins("pitch >= 0, finite"),
    "rafter_length": ins("run > 0, pitch >= 0"),
    "prismoidal_volume": ins("a1, am, a2 >= 0, length > 0"),
    "average_end_area_volume": ins("a1, a2 >= 0, length > 0"),
    "frustum_volume": ins(
        "a1, a2 >= 0, height > 0; slope in a1, a2 is unbounded at 0 (square root)"
    ),
    "cone_frustum_volume": ins("r1, r2 >= 0, height > 0"),
    "spherical_cap_volume": ins("radius > 0, 0 <= height <= 2 radius"),
    "truncated_prism_volume": ins("9 finite numbers; triangle area > 0"),
    "roof_surface_area": ins("plan_area > 0, pitch >= 0"),
    "gable_end_area": ins("span > 0, pitch >= 0"),
    "hip_valley": ins("rise, pitch_a, pitch_b > 0"),
    "hip_valley_at_corner": ins("rise, pitch_a, pitch_b > 0, 0 < corner < pi"),
    "rafter_cuts": ins("pitch_a, pitch_b > 0"),
    "arc_from_chord_rise": ins("chord > 0, rise > 0"),
    "arc_from_radius_angle": ins("radius > 0, 0 < angle < 2 pi"),
    "resultant_slope": ins("running, cross finite"),
    "curved_ramp_slopes": ins("rise, turn, centre_radius, width > 0; width < 2 centre_radius"),
    "ramp_layout": ins(
        "total_rise, max_slope, max_run_rise > 0, landing >= 0; at most 16 777 216 runs"
    ),
    "shadow_angles": ins("altitude in [-pi/2, pi/2]; azimuth, wall_azimuth in [-2 pi, 2 pi]"),
    "overhang_shade": ins("projection, height > 0, gap >= 0, 0 <= vertical_angle < pi/2"),
    "overhang_projection": ins(
        "gap >= 0, height > 0, 0 < vertical_angle < pi/2, 0 <= fraction <= 1"
    ),
    "fin_shade": ins("projection, width > 0, gap >= 0, |horizontal_angle| < pi/2"),
    "finite_overhang_shade": ins(
        "projection, width, height > 0, gap, left, right >= 0, 0 <= "
        "vertical_angle < pi/2, |horizontal_angle| < pi/2"
    ),
    "overhang_fins_shade": ins("as finite_overhang_shade, fin_projection >= 0, width, height > 0"),
    "stair_layout": ins("total_rise, max_riser, tread > 0; at most 16 777 216 risers"),
    "spiral_stair_layout": ins(
        "total_rise, max_riser, turn, walkline_radius > 0; at least 2 risers"
    ),
    "flight_clear_height": ins(
        "total_rise, total_run, opening_height > 0, 0 <= opening_start <= total_run"
    ),
    "winder_clear_height": ins("turn, winder_rise, opening_height > 0, 0 <= opening_angle <= turn"),
    "headroom_opening_start": ins(
        "total_rise, total_run, opening_height, min_clear > 0, min_clear <= opening_height"
    ),
    "stair_landings": ins(
        "total_rise, max_riser, max_flight_rise, tread_depth > 0, landing_depth >= 0"
    ),
    "winder_tread": ins(
        "0 < angle < pi, inner_distance >= 0, stair_width > 0, 0 <= "
        "walkline_distance <= stair_width"
    ),
    "stair_check": out(FLAG),
    "stair_design": out(REC),
    "roof_areas": out(REC),
    "ramp_check": out(FLAG),
    "all_ok": out(FLAG),
    "grid_volume": out(ARR),
    "hip_roof_framing": out(ARR + " and writes a list of groups"),
    "polygon_props": out(ARR),
    "polygon_volume_under_plane": out(ARR),
    "polygon_with_holes_props": out(ARR),
    "polygon_clip_convex": out(ARR),
    "polygon_clip_half_plane": out(ARR),
    "polygon_offset": out(ARR),
    "polygon_triangulate": out(ARR + " and returns integer indices"),
    "window_grid_shade": out(ARR + " (an output slice)"),
    "prismoidal_volume_batch": out(BATCH),
    "average_end_area_volume_batch": out(BATCH),
    "frustum_volume_batch": out(BATCH),
    "cone_frustum_volume_batch": out(BATCH),
    "spherical_cap_volume_batch": out(BATCH),
    "batch_kernel": out(HELP + " (names the kernel)"),
    "force_scalar": out(HELP + " (switches the kernel)"),
}


def public_names() -> list[str]:
    """Read the public function names from the Rust sources."""
    names = set()
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation and scope of their plain function.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        names.update(
            re.findall(r"^\s*pub fn ([a-z_0-9]+)", path.read_text(encoding="utf-8"), re.MULTILINE)
        )
    forms = ("_propagate", "_u")  # the uncertain forms are part of their plain function
    return sorted(
        n
        for n in names
        if not any(n.endswith(f) and n[: -len(f)] in names for f in forms)
    )


def one_sided(f: Callable[[_mpf], _mpf], x: _mpf, side: int) -> _mpf:
    """Estimate a one-sided derivative by a difference quotient at 50 digits."""
    h = mp.mpf(10) ** -20
    return (f(x + side * h) - f(x)) / (side * h) if side > 0 else (f(x) - f(x - h)) / h


def seam(
    description: tuple[str, str],
    left: Callable[[_mpf], _mpf],
    right: Callable[[_mpf], _mpf],
    sample: tuple[_mpf, _mpf | int, str],
) -> tuple[str, str, _mpf, _mpf, _mpf, _mpf, str, str]:
    """Compare two branch formulas at a seam, scaled by the result magnitude."""
    name, where = description
    x, scale, kind_note = sample
    step = abs(right(x) - left(x))
    sl = one_sided(left, x, -1)
    sr = one_sided(right, x, +1)
    std = TYPICAL * abs(scale)
    result = "corner" if step <= RULE_FRACTION * std else "jump"
    return (name, where, step, sl, sr, std, result, kind_note)


def seams() -> list[tuple[str, str, _mpf, _mpf, _mpf, _mpf, str, str]]:
    """Calculate steps and one-sided slopes for the documented seams."""
    pi = mp.pi
    rows = []
    # Clamp of a shading fraction at 1 (overhang_shade; fin_shade has the same clamp form).
    # v(p) = (p tan(a) - gap) / h, projection p crosses the value where v = 1.
    a, gap, h = mp.mpf("0.6"), mp.mpf("0.1"), mp.mpf("1.5")
    px = (h + gap) / mp.tan(a)
    rows.append(
        seam(
            ("overhang_shade, fin_shade", "fraction reaches 1 (clamp)"),
            lambda p: (p * mp.tan(a) - gap) / h,
            lambda _p: mp.mpf(1),
            (px, 1, "slope wrt projection; the result is 1 on the right"),
        )
    )
    px0 = gap / mp.tan(a)
    rows.append(
        seam(
            ("overhang_shade, fin_shade", "fraction reaches 0 (clamp)"),
            lambda _p: mp.mpf(0),
            lambda p: (p * mp.tan(a) - gap) / h,
            (px0, mp.mpf("0.5"), "slope wrt projection; the result is 0 on the left"),
        )
    )
    # Finite overhangs, combined fins and window grids use min(projection, x).
    c, v = mp.mpf("0.8"), mp.mpf("0.9")
    rows.extend(
        (
            seam(
                (
                    "finite_overhang_shade, overhang_fins_shade",
                    "min(projection, bottom / v) changes branch",
                ),
                lambda p: (p * v - gap) / h,
                lambda _p: (c * v - gap) / h,
                (c, mp.mpf("0.5"), "slope wrt projection"),
            ),
            # Wrap of the azimuth difference at +pi: horizontal angle jumps by 2 pi.
            seam(
                ("shadow_angles", "azimuth - wall_azimuth passes +pi (wrap), horizontal angle"),
                lambda d: d,
                lambda d: d - 2 * pi,
                (pi, mp.mpf("1"), "d = azimuth - wall_azimuth; vertical angle is continuous"),
            ),
        )
    )
    # Counts: ceil(total_rise / max_riser) changes at an integer quotient.
    tr, mr = mp.mpf(3), mp.mpf("0.2")
    k = int(tr / mr)
    for fn, label in (("stair_layout, spiral_stair_layout", "riser"), ("ramp_layout", "run_rise")):
        rows.append(
            seam(
                (fn, "ceil(total_rise / limit) passes an integer, " + label + " = total_rise / n"),
                lambda t: mp.fdiv(t, k),
                lambda t: mp.fdiv(t, k + 1),
                (tr, mr, "slopes wrt total_rise; the count n also jumps by 1"),
            )
        )
    rows.append(
        seam(
            ("stair_landings", "ceil of the riser count or flight count changes"),
            lambda t: mp.fdiv(t, k),
            lambda t: mp.fdiv(t, k + 1),
            (tr, mr, "slopes wrt total_rise; counts jump by 1"),
        )
    )

    # Segment factor of the arc: series below 1 radian, a - sin(a) from 1 radian.
    def series(x: _mpf) -> _mpf:
        q = mp.fmul(x, x)
        t = x * q / 6
        s = t
        for i in range(1, 13):
            t = -t * q / ((2 * i + 2) * (2 * i + 3))
            s += t
            if abs(t) <= mp.mpf(2) ** -52 * abs(s):
                break
        return s

    rows.append(
        seam(
            (
                "arc_from_radius_angle, arc_from_chord_rise",
                "segment factor, series below 1 rad, a - sin a from 1 rad",
            ),
            series,
            lambda x: x - mp.sin(x),
            (
                mp.mpf(1),
                mp.mpf("0.1"),
                "step is the stop error of the series in f64 terms; the formula is equal",
            ),
        )
    )
    return rows


def fmt(x: _mpf) -> str:
    """Format a high precision value to six significant digits."""
    return str(mpmath.nstr(x, 6))


def main() -> None:
    """Validate coverage and write the scope page."""
    names = public_names()
    missing = [n for n in names if n not in FUNCS]
    extra = [n for n in FUNCS if n not in names]
    if missing or extra:
        sys.exit(f"unclassified: {missing}; not in src: {extra}")
    lines = [
        "# Uncertainty scope of the public functions",
        "",
        (
            "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` "
            f"(mpmath at {mp.dps} digits). Do not edit by hand."
        ),
        "",
        (
            "A function is **in scope** when it takes real numbers (`f64` or "
            "`f32`) and returns a number or a small"
        ),
        (
            "record of numbers. It is **not in scope** when it is exact or "
            "integer, takes arrays or callbacks, is a"
        ),
        "batch or SIMD function, or is a helper. The plain call of every function stays unchanged.",
        "",
        "## Functions",
        "",
        "| Function | Scope | Input limits or reason |",
        "| --- | --- | --- |",
    ]
    for n in names:
        kind, text = FUNCS[n]
        lines.append(f"| `{n}` | {'in scope' if kind == 'in' else 'not in scope'} | {text} |")
    lines += [
        "",
        "## Seams",
        "",
        (
            "A seam is a place where the formula, a table row, a clamp, a count or "
            "a regime changes. Step is the"
        ),
        (
            "absolute change of the value across the seam. Slopes are one-sided "
            "derivatives. Rule: a seam is a"
        ),
        (
            "**corner** when the step is at most 1 % of the std_dev that the "
            "caller can expect, and a **jump**"
        ),
        (
            "otherwise. The std_dev column states a typical std_dev of 1 % of the "
            "size of the result at the seam;"
        ),
        (
            "the sample inputs are in the generator. Domain limits (an error "
            "outside) are not seams: they are"
        ),
        "in the table above.",
        "",
        "| Functions | Seam | Step | Slope left | Slope right | Typical std_dev | Result |",
        "| --- | --- | --- | --- | --- | --- | --- |",
    ]
    for name, where, step, sl, sr, std, res, note in seams():
        lines.append(
            f"| {name} | {where}; {note} | {fmt(step)} | {fmt(sl)} "
            f"| {fmt(sr)} | {fmt(std)} | {res} |"
        )
    lines += [
        "",
        "Functions without a row in the seam table have one formula over their whole input range:",
        (
            "`pitch_angle`, `pitch_from_angle`, `slope_factor`, `rafter_length`, "
            "the five volume functions"
        ),
        (
            "`prismoidal_volume`, `average_end_area_volume`, `frustum_volume`, "
            "`cone_frustum_volume` and"
        ),
        (
            "`spherical_cap_volume`, `truncated_prism_volume`, "
            "`roof_surface_area`, `gable_end_area`, `hip_valley`,"
        ),
        (
            "`hip_valley_at_corner`, `rafter_cuts`, `resultant_slope`, "
            "`curved_ramp_slopes`, `flight_clear_height`,"
        ),
        (
            "`winder_clear_height`, `headroom_opening_start` and `winder_tread`. "
            "Their only change of regime is the"
        ),
        "edge of the input limits.",
        "",
    ]
    (ROOT / "docs" / "uncertainty-scope.md").write_text("\n".join(lines), encoding="utf-8")


main()
