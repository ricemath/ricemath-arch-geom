"""Generate whole-task fixtures (stair_design, roof_areas); run with the approved oracle Python."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform

mp = importlib.import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
LIMITS = [150.0, 190.0, 250.0, 320.0, 590.0, 650.0]
STAIRS = [
    [2800.0, 175.0, 280.0, 2500.0, 2000.0],
    [3000.0, 190.0, 250.0, 2700.0, 2000.0],
    [2600.0, 180.0, 300.0, 2400.0, 2050.0],
    [1000.0, 200.0, 260.0, 2300.0, 2000.0],
]
# kind 0 is a gable roof, kind 1 a hip roof: kind, length, width, pitch, overhang
ROOFS = [
    [0.0, 10.0, 8.0, 0.5, 0.5],
    [1.0, 12.0, 8.0, 0.75, 0.5],
    [0.0, 7.5, 9.25, 0.3, 0.0],
    [1.0, 9.0, 9.0, 1.1, 0.25],
    [1.0, 14.5, 6.0, 0.4, 0.6],
]
ERRORS = {
    "stair_design": [
        ([0.0, 175.0, 280.0, *LIMITS, 2500.0, 2000.0], "total_rise"),
        ([2800.0, 175.0, 280.0, *LIMITS, 1500.0, 2000.0], "min_clear"),
    ],
    "roof_areas": [
        ([0.0, 10.0, 8.0, 0.0, 0.5], "pitch"),
        ([1.0, 7.0, 8.0, 0.5, 0.5], "length"),
    ],
}


def oracle(name: str, a: list[float]) -> list:
    """Compute O in 60-digit mpmath."""
    v = list(map(mp.mpf, a))
    if name == "stair_design":
        rise, max_riser, tread = v[:3]
        lim, height, clear = v[3:9], v[9], v[10]
        n = max(mp.ceil(rise / max_riser), 1)
        riser = rise / n
        run = (n - 1) * tread
        s = 2 * riser + tread
        ok = lim[0] <= riser <= lim[1] and lim[2] <= tread <= lim[3] and lim[4] <= s <= lim[5]
        start = (height - clear) * run / rise if n > 1 else mp.mpf(0)
        return [n, riser, n - 1, run, mp.atan2(riser, tread), (n - 1) * mp.hypot(riser, tread),
                s, int(ok), start]
    kind, length, width, pitch, over = v
    big_l, big_w = length + 2 * over, width + 2 * over
    f = mp.sqrt(1 + pitch**2)
    half = big_w / 2
    common = [big_l * big_w, big_l * big_w * f]
    if kind == 0:
        mid = [2 * big_l, big_l, 4 * half * f, 0, 2 * (width / 2) ** 2 * pitch]
    else:
        mid = [2 * (big_l + big_w), big_l - big_w, 0, 4 * half * mp.sqrt(2 + pitch**2), 0]
    return [*common, *mid, half * pitch, half * f]


def route_x(name: str, a: list[float]) -> list[float]:
    """Compute X with plain float64 math and different operation order."""
    if name == "stair_design":
        rise, max_riser, tread = a[:3]
        lim, height, clear = a[3:9], a[9], a[10]
        n = max(math.ceil(rise / max_riser), 1)
        riser = rise / n
        run = tread * (n - 1)
        s = riser + riser + tread
        ok = lim[0] <= riser <= lim[1] and lim[2] <= tread <= lim[3] and lim[4] <= s <= lim[5]
        start = (height - clear) / rise * run if n > 1 else 0.0
        return [float(n), riser, float(n - 1), run, math.atan(riser / tread),
                (n - 1) * math.sqrt(riser * riser + tread * tread), s, float(ok), start]
    kind, length, width, pitch, over = a
    big_l, big_w = length + over * 2, width + over * 2
    f = math.sqrt(1 + pitch * pitch)
    half = big_w * 0.5
    plan = big_l * big_w
    if kind == 0:
        mid = [big_l * 2, big_l, half * f * 4, 0.0, width * width * pitch * 0.5]
    else:
        hip = half * 4 * math.sqrt(2 + pitch * pitch)
        mid = [(big_l + big_w) * 2, big_l - big_w, 0.0, hip, 0.0]
    return [plan, plan * f, *mid, half * pitch, half * f]


def generate(date: str) -> None:
    """Write tests/data/whole_task.tsv."""
    eps = 2.0**-52
    rows = []
    largest = mp.mpf(0)
    cases = {
        "stair_design": [[*s[:3], *LIMITS, *s[3:]] for s in STAIRS],
        "roof_areas": ROOFS,
    }
    for name, plist in cases.items():
        for case, args in enumerate(plist):
            exact, xs = oracle(name, args), route_x(name, args)
            for index, (exact_value, x) in enumerate(zip(exact, xs, strict=True)):
                o = mp.mpf(exact_value)
                scale = abs(float(o)) or 1.0
                if abs(float(o) - x) > 1e-9 * scale:
                    message = f"routes O and X differ: {name} case {case} index {index}"
                    raise SystemExit(message)
                largest = max(largest, abs(o - mp.mpf(x)) / scale)
                rows.append([name, "-", f"c{case}", ",".join(map(repr, args)), index, "-",
                             float(o), scale, 64, x])
        for case, (args, error) in enumerate(ERRORS[name]):
            rows.append([name, "-", f"e{case}", ",".join(map(repr, args)), 0,
                         f"InvalidInput:{error}", "-", "-", "-", "-"])
    header = [(f"# generator: tools/oracle/gen_whole_task.py 1.0; "
               f"python {platform.python_version()}; "
               f"mpmath {mp.__version__}; date {date}; precision: 60 digits; inputs float64; "
               f"O/X max {float(largest):.3e}; O: |y-o| <= k*eps*scale; "
               "X: |y-x| <= k*eps*scale + |x-o|; scale=|o| (1 for zero); "
               "stair_design fields: risers, riser, treads, total_run, angle, nosing_line, "
               "step_sum, all_ok, opening_start (0 when no tread); "
               "args: total_rise, max_riser, tread, six limits, opening_height, min_clear; "
               "roof_areas fields: plan_area, roof_area, eave, ridge, rake, hip, gable_wall, "
               "rise, rafter; args: kind (0 gable, 1 hip), length, width, pitch, overhang."),
              "\t".join(COLUMNS)]
    path = ROOT / "tests" / "data" / "whole_task.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(header + ["\t".join(map(str, r)) for r in rows]) + "\n",
                    encoding="utf-8")
    del eps


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        generate(parser.parse_args().date)
