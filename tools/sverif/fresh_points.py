"""Generate fresh numpy/math checks; mark unavailable high-precision routes explicitly."""
from __future__ import annotations

import argparse
import importlib
import importlib.metadata
import math
import pathlib
import sys
from datetime import UTC, datetime

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
def special(name: str, a: list[float]) -> float:
    """Evaluate plain closed forms independently of Rust using math/numpy (route X)."""
    p, q, r, s = (a + [0.0] * 4)[:4]
    scalar = {
        "pitch_angle": lambda: math.atan2(p, q),
        "pitch_from_angle": lambda: math.tan(p),
        "slope_factor": lambda: math.hypot(1, p),
        "rafter_length": lambda: p * math.hypot(1, q),
        "prismoidal_volume": lambda: s * (p + 4 * q + r) / 6,
        "average_end_area_volume": lambda: r * (p + q) / 2,
        "frustum_volume": lambda: r * (p + q + math.sqrt(p * q)) / 3,
        "cone_frustum_volume": lambda: math.pi * r * (p * p + p * q + q * q) / 3,
        "spherical_cap_volume": lambda: math.pi * q * q * (p - q / 3),
        "roof_surface_area": lambda: p * math.hypot(1, q),
        "gable_end_area": lambda: p * p * q / 4,
        "resultant_slope": lambda: math.hypot(p, q),
        "overhang_shade": lambda: min(1, max(0, (p * math.tan(s) - q) / r)),
        "overhang_projection": lambda: (p + q * s) / math.tan(r),
        "fin_shade": lambda: min(1, max(0, (p * abs(math.tan(s)) - q) / r)),
    }
    return scalar[name]()
def reference(name: str, a: list[float]) -> list[float]:
    """Return scalar or structured independent reference values."""
    try:
        return [special(name, a)]
    except KeyError:
        return structured(name, a)
def structured(name: str, a: list[float]) -> list[float]:
    """Calculate geometric structures and discrete check flags."""
    p, q, r, s = (a + [0.0] * 4)[:4]
    if name.startswith("arc_from_"):
        radius, angle = (
            ((p * p / 4 + q * q) / (2 * q), 4 * math.atan2(2 * q, p))
            if name.endswith("rise")
            else (p, q)
        )
        return [radius, angle, 2*radius*math.sin(angle/2),
                2*radius*math.sin(angle/4)**2, radius*angle,
                radius*radius*(angle-math.sin(angle))/2]
    if name in ("stair_layout", "ramp_layout", "spiral_stair_layout"):
        n = max(math.ceil(p / (r if name == "ramp_layout" else q)), 1)
        h, t = p / n, n - 1
        if name == "stair_layout":
            return [n, h, t, t * r, math.atan2(h, r), t * math.hypot(r, h), 2 * h + r]
        if name == "ramp_layout":
            return [n, h, h / q, math.hypot(h / q, h), n * h / q + t * s, math.atan(q)]
        return [n, h, t, r / t, s * r / t, math.atan2(h, s * r / t), h * 2 * math.pi / (r / t)]
    if name == "stair_check":
        flags = [r <= p <= s, a[4] <= q <= a[5], a[6] <= 2 * p + q <= a[7]]
        return [*map(float, flags), float(all(flags))]
    return checks(name, a)
def checks(name: str, a: list[float]) -> list[float]:
    """Evaluate caller limits and other geometric results."""
    p, q, r, s = (a + [0.0] * 4)[:4]
    if name == "ramp_check":
        flags = [p / q <= r, p <= s]
        return [*map(float, flags), float(all(flags))]
    return extended(name, a)
def extended(name: str, a: list[float]) -> list[float]:
    """Calculate planes, grids and polygon moments."""
    p, q, r, s = (a + [0.0] * 4)[:4]
    if name in ("hip_valley", "hip_valley_at_corner"):
        corner = s if name.endswith("corner") else math.pi / 2
        x, y = (p / r + p / q * math.cos(corner)) / math.sin(corner), p / q
        plan = math.hypot(x, y)
        return [
            plan,
            math.hypot(plan, p),
            p / plan,
            math.atan2(y, x),
            math.atan2(
                math.sqrt(
                    q * q + r * r + 2 * q * r * math.cos(corner) + (q * r * math.sin(corner)) ** 2
                ),
                1 - q * r * math.cos(corner),
            ),
        ]
    if name == "curved_ramp_slopes":
        return [p / ((r - s / 2) * q), p / (r * q), p / ((r + s / 2) * q), math.hypot(r * q, p)]
    if name == "shadow_angles":
        horizontal = (q - r + math.pi) % (2 * math.pi) - math.pi
        facing = p > 0 and abs(horizontal) < math.pi / 2
        return [
            horizontal,
            math.atan2(math.sin(p), math.cos(p) * math.cos(horizontal)) if facing else 0,
            float(facing),
        ]
    if name == "grid_volume":
        z = np.array(a[4:]).reshape(-1, int(p)) - s
        return [float(np.sum((z[:-1, :-1] + z[1:, :-1] + z[:-1, 1:] + z[1:, 1:]) * q * r / 4))]
    if name == "truncated_prism_volume":
        return [abs((r - p) * (a[5] - q) - (a[4] - p) * (s - q)) * sum(a[6:]) / 6]
    return polygons(name, a)
def polygons(name: str, a: list[float]) -> list[float]:
    """Compute independent boundary sums or clipped shadow area."""
    p, q, r = (a + [0.0] * 3)[:3]
    if name == "finite_overhang_shade":
        dx, dy = p*math.tan(a[7]), p*math.tan(a[6])
        shape = [np.array(v) for v in ((-a[4],r+a[3]), (q+a[5],r+a[3]),
                 (q+a[5]-dx,r+a[3]-dy), (-a[4]-dx,r+a[3]-dy))]
        for axis, bound, sign in ((0,0,1), (0,q,-1), (1,0,1), (1,r,-1)):
            output = []
            for u, v in zip(shape, shape[1:]+shape[:1], strict=True):
                du, dv = sign*(u[axis]-bound), sign*(v[axis]-bound)
                if du >= 0:
                    output.append(u)
                if (du < 0) != (dv < 0):
                    output.append(u+du/(du-dv)*(v-u))
            shape = output
        cross = sum(u[0]*v[1]-u[1]*v[0]
                    for u,v in zip(shape,shape[1:]+shape[:1],strict=True))
        return [float(abs(cross)/(2*q*r))]
    if name == "polygon_with_holes_props":
        outer, hole = polygons("polygon_props", a[:8]), polygons("polygon_props", a[8:])
        area = outer[0]-hole[0]
        return [area, area, outer[2]+hole[2],
                (outer[0]*outer[3]-hole[0]*hole[3])/area,
                (outer[0]*outer[4]-hole[0]*hole[4])/area]
    points = np.array(a[3:] if name == "polygon_volume_under_plane" else a).reshape(-1, 2)
    following = np.roll(points, -1, axis=0)
    cross = points[:, 0] * following[:, 1] - following[:, 0] * points[:, 1]
    area = float(np.sum(cross)) / 2
    centre = np.sum((points + following) * cross[:, None], axis=0) / (6 * area)
    if name == "polygon_volume_under_plane":
        return [abs(area) * (p + q * centre[0] + r * centre[1])]
    return [abs(area), area, float(np.sum(np.linalg.norm(following - points, axis=1))), *centre]
def main() -> None:
    """Draw three main-range perturbations per available function and reject fixture duplicates."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=pathlib.Path)
    options = parser.parse_args()
    if options.upstream_src:
        parser.error("PROVENANCE permits package documentation, not upstream source code")
    generate()
def generate() -> None:
    """Import authorized oracle modules, then write fallback points when unavailable."""
    modules = ["formulas", "gen_curved_ramp", "gen_finite_overhang", "gen_fixtures",
               "gen_grid_volume", "gen_polygon_holes", "gen_roof_corner", "gen_spiral_stair",
               "mirror"]
    missing = []
    for module in modules:
        try:
            importlib.import_module(module)
        except ModuleNotFoundError as error:
            missing.append(str(error))
    version = "unavailable" if missing else importlib.metadata.version("mpmath")
    write_points(missing, version)
def collect() -> tuple:
    """Collect committed input tuples and modest seed inputs."""
    files = [*ROOT.glob("tests/fixtures/*.tsv"), *ROOT.glob("tests/data/*.tsv")]
    seeds, old = {}, {"f64": set(), "f32": set()}
    for path in files:
        for line in path.read_text().splitlines():
            fields = line.split("\t")
            if len(fields) != 10 or fields[0] == "function" or line.startswith("#"):
                continue
            name, args = fields[0], fields[3]
            values = [float(v) for v in args.replace(";", ",").split(",") if v]
            for kind, cast in (("f64", float), ("f32", np.float32)):
                with np.errstate(over="ignore"):
                    old[kind].add((name, tuple(float(cast(v)) for v in values)))
            if fields[5] == "-" and all(math.isfinite(v) and abs(v) < 1e6 for v in values):
                seeds.setdefault(name, values)
    return seeds, old
def write_points(missing: list[str], version: str) -> None:
    """Write independent fallback references for target-rounded draws."""
    seeds, old = collect()
    today = datetime.now(UTC).date()
    width = max(map(len, seeds.values()))
    rows = [
        f"# generator: tools/sverif/fresh_points.py {today} mpmath {version} upstream none",
        f"# numpy {np.__version__}; O unavailable; independent math/numpy X; k=16.",
        "type\tfunction\targs\tindex\to\tx\tk\tscale\tx_roundoff\t"
        + "\t".join(f"input{i}" for i in range(width)),
    ]
    for kind, cast in (("f64", float), ("f32", np.float32)):
        for name, seed in sorted(seeds.items()):
            for factor in (1.03125, 1.0625, 1.09375):
                args = [float(cast(v * factor)) for v in seed]
                if name == "overhang_projection":
                    args[3] = float(cast(seed[3] / factor))
                if name == "grid_volume":
                    args[0] = seed[0]
                if (name, tuple(args)) in old[kind]:
                    args[0] = float(cast(args[0] + 0.03125 * factor))
                assert (name, tuple(args)) not in old[kind], name
                old[kind].add((name, tuple(args)))
                values = reference(name, args)
                for index, value in enumerate(values):
                    rounding = (4*np.finfo(float).eps*values[0]**2*abs(values[1])
                                if name.startswith("arc_") and index == 5 else 0)
                    row = [kind, name, ",".join(map(repr, args)), index, "-",
                           format(value, ".17g"), 16, abs(value) or 1, rounding]
                    rows.append("\t".join(map(str, [*row, *args, *["-"]*(width-len(args))])))
    target = ROOT / "tests/sverif/generated/fresh_points.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(rows) + "\n")
    print(f"Wrote {len(rows) - 3} component checks; SKIPPED O: {sorted(set(missing))}")
if __name__ == "__main__":
    main()
