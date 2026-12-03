"""Write tests/fixtures/cases.tsv, cases_f32.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
AGREE = 1e-30
HALF_PI = math.pi / 2


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = mi.Mirror(dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.big = float(np.finfo(dtype).max)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.os_diff = 0.0
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def note_s(self, o: mp.mpf, s: mp.mpf, scale: float, key: tuple) -> None:
        """Compare route O with route S; stop when they differ by more than AGREE * scale."""
        d = float(abs(o - s)) / scale
        self.os_diff = max(self.os_diff, d)
        self.os_rows += 1
        if not d <= AGREE:
            msg = f"routes O and S differ: {key} {o} {s} (relative {d:.3e})"
            raise ValueError(msg)

    def case(self, key: tuple, args: list[float], *routes: list | None, exact: tuple = ()) -> None:
        """Add the value rows of one case (one row per index), or one error row.

        key = (function, case). routes = (os, mirror, xs, ss), the last two optional.
        os: route O values ([] = the zero-area error). An oracle value
        that overflows the type gives a NotFinite row. exact: the indices of counts and flags,
        where the mirror must give the oracle value exactly. Route X is kept when
        |x - o| <= 1e-6 (scale + |o|).
        """
        function, case = key
        os, mirror, xs, ss = (*routes, None, None)[:4]
        if not os:
            if mirror != []:
                msg = f"mirror misses the zero area: {key} {args}"
                raise ValueError(msg)
            self.error_row(function, case, args, "InvalidInput:vertices")
            return
        ofs = [float(o) if abs(o) < mp.mpf(10) ** 300 else math.inf for o in os]
        if not all(abs(v) <= self.big for v in ofs):
            if mirror is not None:
                msg = f"mirror finite but oracle not: {key} {args}"
                raise ValueError(msg)
            self.error_row(function, case, args, "NotFinite")
            return
        if mirror is None:
            msg = f"mirror not finite: {key} {args} o={ofs}"
            raise ValueError(msg)
        for i, of in enumerate(ofs):
            s = None if ss is None else ss[i]
            x = None if xs is None else xs[i]
            self.index_row((*key, i), args, (os[i], of, s, float(mirror[i])), x, exact=i in exact)

    def index_row(self, key: tuple, args: list[float], o4: tuple, x: float | None,
                  *, exact: bool) -> None:
        """Add the value row of one index: o4 = (route O, its float64, route S or None, mirror)."""
        function, case, i = key
        o, of, s, y = o4
        scale = abs(of) if of != 0 else 1.0
        if s is not None:
            self.note_s(o, s, scale, key)
        err = abs(y - of) / (self.eps * scale)
        if exact and err != 0:
            msg = f"mirror differs on an exact value: {key} {args}"
            raise ValueError(msg)
        self.worst[function] = max(self.worst.get(function, 0.0), err)
        k = max(16.0, pow2ceil(4 * err)) if err > 0 else 16.0
        xv = "-"
        if x is not None and math.isfinite(x):
            if abs(x - of) <= 1e-6 * (scale + abs(of)):
                xv = text(x)
            else:
                self.x_dropped += 1
        self.rows.append([function, "-", case, ",".join(text(a) for a in args), str(i), "-",
                          text(of), text(scale), text(k), xv])

    def error_row(self, function: str, case: str, args: list[float], error: str) -> None:
        """Add one error row."""
        self.rows.append([function, "-", case, ",".join(text(a) for a in args), "0", error,
                          "nan", "nan", "nan", "-"])

    def errors(self, function: str, bad: list[tuple[list[float], str]]) -> None:
        """Add the input error rows of a function: (args, argument name)."""
        for i, (args, name) in enumerate(bad):
            self.error_row(function, f"bad{i}_{name}", [self.r(a) for a in args],
                           f"InvalidInput:{name}")


def mpa(args: list[float]) -> list[mp.mpf]:
    """Return the exact mpmath values of the inputs."""
    return [fo.mpf(a) for a in args]


def fl(v: list | None) -> list | None:
    """Return a list of float64 values (route X), or None."""
    return None if v is None else [float(x) for x in v]


# ---- pitch (seed) --------------------------------------------------------------------------


def gen_pitch(w: Writer) -> None:
    """Rows of pitch_angle, pitch_from_angle, slope_factor, rafter_length."""
    for i, raw in enumerate([(0.0, 1.0), (1.0, 12.0), (4.0, 12.0), (6.0, 12.0), (12.0, 12.0),
                             (24.0, 12.0), (1.0, 1e-6), (1e30, 1.0), (1e-30, 1.0), (3.0, 4.0),
                             (7.0, 24.0), (0.35, 2.4)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("pitch_angle", f"a{i}"), args, [fo.pitch_angle(*m)], w.m.pitch_angle(*args),
               [math.atan2(*args)], [fo.pitch_angle_s(*m)])
    w.errors("pitch_angle", [([-1.0, 1.0], "rise"), ([1.0, 0.0], "run"),
                             ([math.nan, 1.0], "rise"), ([1.0, math.inf], "run")])
    for i, a0 in enumerate([0.0, 0.1, math.pi / 12, math.pi / 6, math.pi / 4, math.pi / 3, 1.5,
                            1.5707963, 1e-20, 0.4636476090008061]):
        args = [w.r(a0)]
        m = mpa(args)
        w.case(("pitch_from_angle", f"t{i}"), args, [fo.pitch_from_angle(*m)],
               w.m.pitch_from_angle(*args), [math.tan(args[0])], [fo.pitch_from_angle_s(*m)])
    w.errors("pitch_from_angle", [([-0.1], "angle"), ([HALF_PI], "angle"),
                                  ([math.nan], "angle"), ([2.0], "angle")])
    for i, p0 in enumerate([0.0, 1 / 12, 0.5, 1.0, 2.0, 1e-10, 1e10, 1e30, 3e38, 0.75]):
        args = [w.r(p0)]
        m = mpa(args)
        w.case(("slope_factor", f"f{i}"), args, [fo.slope_factor(*m)], w.m.slope_factor(*args),
               [math.hypot(1.0, args[0])], [fo.slope_factor_s(*m)])
    w.errors("slope_factor", [([-1.0], "pitch"), ([math.nan], "pitch"), ([math.inf], "pitch")])
    for i, raw in enumerate([(12.0, 0.5), (4.2, 0.75), (1.0, 0.0), (1e-30, 1.0), (1e30, 1e10),
                             (6000.0, 1.732), (2.5, 3.0), (0.6, 1 / 3)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("rafter_length", f"r{i}"), args, [fo.rafter_length(*m)],
               w.m.rafter_length(*args), [args[0] * math.hypot(1.0, args[1])],
               [fo.rafter_length_s(*m)])
    w.errors("rafter_length", [([0.0, 1.0], "run"), ([1.0, -1.0], "pitch"),
                               ([math.nan, 1.0], "run"), ([1.0, math.inf], "pitch")])


# ---- stairs and ramps ----------------------------------------------------------------------


def x_stair(args: list[float]) -> list[float]:
    """Return route X of stair_layout (float64, plain forms)."""
    total, mr, tread = args
    n = max(math.ceil(total / mr), 1)
    r = total / n
    t = n - 1
    return [n, r, t, t * tread, math.atan(r / tread), math.sqrt((t * tread) ** 2 + (t * r) ** 2),
            2 * r + tread]


def gen_stair(w: Writer) -> None:
    """Rows of stair_layout and stair_check."""
    for i, raw in enumerate([(2800.0, 175.0, 280.0), (2700.0, 180.0, 270.0),
                             (3000.0, 190.0, 250.0), (2.8, 0.19, 0.28), (108.0, 7.75, 10.0),
                             (100.0, 200.0, 300.0), (1e-30, 1.0, 1.0), (1e6, 0.1, 0.3),
                             (16.0, 1.0, 3e37), (3150.0, 170.0, 290.0), (1.0, 0.125, 0.25)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("stair_layout", f"s{i}"), args, fo.stair_layout(*m), w.m.stair_layout(*args),
               x_stair(args), fo.stair_layout_s(*m), exact=(0, 2))
    w.errors("stair_layout", [([0.0, 175.0, 280.0], "total_rise"),
                              ([2800.0, -1.0, 280.0], "max_riser"),
                              ([2800.0, 175.0, math.nan], "tread"),
                              ([1e9, 1e-3, 1.0], "max_riser"),
                              ([math.inf, 175.0, 280.0], "total_rise")])
    lim = [120.0, 185.0, 255.0, 330.0, 560.0, 680.0]
    for i, raw in enumerate([(175.0, 280.0), (190.0, 280.0), (175.0, 240.0), (180.0, 340.0),
                             (120.0, 255.0), (185.0, 330.0), (185.0, 310.0), (150.0, 300.0),
                             (184.5, 254.5)]):
        args = [w.r(a) for a in (*raw, *lim)]
        m = mpa(args)
        o = fo.stair_check(m)
        w.case(("stair_check", f"c{i}"), args, [mp.mpf(v) for v in o], w.m.stair_check(args),
               [float(v) for v in o], [mp.mpf(v) for v in fo.stair_check_s(m)],
               exact=(0, 1, 2, 3))
    w.errors("stair_check", [([0.0, 280.0, *lim], "riser"),
                             ([175.0, math.nan, *lim], "tread"),
                             ([175.0, 280.0, 200.0, 185.0, *lim[2:]], "riser_max"),
                             ([175.0, 280.0, *lim[:2], -1.0, *lim[3:]], "tread_min"),
                             ([175.0, 280.0, *lim[:5], math.inf], "step_sum_max"),
                             ([175.0, 280.0, *lim[:4], 700.0, 680.0], "step_sum_max")])


def x_ramp(args: list[float]) -> list[float]:
    """Return route X of ramp_layout (float64, plain forms)."""
    total, slope, mr, landing = args
    n = max(math.ceil(total / mr), 1)
    h = total / n
    run = h / slope
    return [n, h, run, math.sqrt(run * run + h * h), n * run + (n - 1) * landing,
            math.atan(slope)]


def gen_ramp(w: Writer) -> None:
    """Rows of ramp_layout and ramp_check."""
    for i, raw in enumerate([(760.0, 1 / 12, 760.0, 1500.0), (1500.0, 1 / 12, 750.0, 1500.0),
                             (1000.0, 0.05, 750.0, 1500.0), (30.0, 1 / 20, 30.0, 60.0),
                             (0.9, 1 / 15, 0.5, 1.5), (1e-30, 0.1, 1.0, 0.0),
                             (5000.0, 0.0625, 760.0, 0.0), (1e30, 1e-10, 1e30, 0.0),
                             (2.25, 0.07, 0.4, 1.2)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("ramp_layout", f"r{i}"), args, fo.ramp_layout(*m), w.m.ramp_layout(*args),
               x_ramp(args), fo.ramp_layout_s(*m), exact=(0,))
    w.errors("ramp_layout", [([0.0, 0.1, 1.0, 1.0], "total_rise"),
                             ([1.0, 0.0, 1.0, 1.0], "max_slope"),
                             ([1.0, 0.1, math.nan, 1.0], "max_run_rise"),
                             ([1.0, 0.1, 1.0, -1.0], "landing"),
                             ([1e9, 0.1, 1e-3, 1.0], "max_run_rise")])
    for i, raw in enumerate([(500.0, 7000.0, 1 / 12, 760.0), (500.0, 5000.0, 1 / 12, 760.0),
                             (800.0, 12000.0, 1 / 12, 760.0), (1.0, 20.0, 0.05, 1.0),
                             (0.3, 4.0, 0.08, 0.75), (900.0, 9000.0, 0.05, 750.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        o = fo.ramp_check(m)
        w.case(("ramp_check", f"c{i}"), args, [mp.mpf(v) for v in o], w.m.ramp_check(args),
               [float(v) for v in o], [mp.mpf(v) for v in fo.ramp_check_s(m)], exact=(0, 1, 2))
    w.errors("ramp_check", [([0.0, 1.0, 0.1, 1.0], "rise"), ([1.0, math.inf, 0.1, 1.0], "run"),
                            ([1.0, 1.0, -0.1, 1.0], "max_slope"),
                            ([1.0, 1.0, 0.1, math.nan], "max_run_rise")])


# ---- polygons ------------------------------------------------------------------------------


def shift(pts: list, dx: float, dy: float) -> list:
    """Return the points moved by (dx, dy)."""
    return [(x + dx, y + dy) for x, y in pts]


def flat(pts: list) -> list[float]:
    """Return the points as a flat list x0, y0, x1, y1, ..."""
    return [c for p in pts for c in p]


def pairs(args: list[float]) -> list:
    """Return the points of a flat list."""
    return [(args[i], args[i + 1]) for i in range(0, len(args), 2)]


def x_polygon(pts: list) -> list[float]:
    """Return route X: the numpy shoelace sums about (0, 0), no local origin (a coarse check)."""
    x = np.array([p[0] for p in pts])
    y = np.array([p[1] for p in pts])
    xn, yn = np.roll(x, -1), np.roll(y, -1)
    c = x * yn - xn * y
    s2 = float(np.sum(c))
    if s2 == 0:
        return [math.nan] * 5
    per = float(np.sum(np.hypot(xn - x, yn - y)))
    return [abs(s2) / 2, s2 / 2, per, float(np.sum((x + xn) * c)) / (3 * s2),
            float(np.sum((y + yn) * c)) / (3 * s2)]


SQUARE = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
L_ROOM = [(0.0, 0.0), (6.0, 0.0), (6.0, 3.0), (3.5, 3.0), (3.5, 7.25), (0.0, 7.25)]
HEX = [(2.0 + 5.0 * math.cos(k * math.pi / 3), -3.0 + 5.0 * math.sin(k * math.pi / 3))
       for k in range(6)]
ARROW = [(0.0, 0.0), (4.0, 2.0), (0.0, 4.0), (1.0, 2.0)]
FAR = shift([(0.1, 0.2), (10.3, 0.2), (10.3, 5.7), (0.1, 5.7)], 1e6, 2e6)
POLYGONS = [SQUARE, SQUARE[::-1], L_ROOM, [(0.0, 0.0), (4.0, 0.0), (1.0, 3.0)], FAR,
            [(0.0, 0.0), (1.0, 1e-9), (2.0, 0.0)], HEX, [*SQUARE, SQUARE[0]],
            [(c * 1e12, d * 1e12) for c, d in SQUARE], [(c * 1e20, d * 1e20) for c, d in L_ROOM],
            ARROW, [(c * 1e-10, d * 1e-10) for c, d in L_ROOM],
            shift(L_ROOM, -250.75, 1830.5), shift(HEX, 3e9, -7e8)]


def gen_polygon(w: Writer) -> None:
    """Rows of polygon_props and polygon_volume_under_plane."""
    for i, pts in enumerate(POLYGONS):
        args = [w.r(a) for a in flat(pts)]
        m = pairs(mpa(args))
        p32 = pairs(args)
        w.case(("polygon_props", f"p{i}"), args, fo.polygon(m), w.m.polygon(p32),
               x_polygon(p32), fo.polygon_s(m))
    w.errors("polygon_props", [([0.0, 0.0, 1.0, 1.0], "vertices"),
                               ([0.0, 0.0, 1.0, 0.0, math.nan, 1.0], "vertices"),
                               ([0.0, 0.0, 1.0, 1.0, 2.0, 2.0], "vertices"),
                               ([0.0, 0.0, math.inf, 0.0, 1.0, 1.0], "vertices"),
                               ([1.0], "vertices")])
    planes = [(0.3, 0.0, 0.0), (1.0, 0.02, -0.01), (-2.5, 0.125, 0.25), (0.15, -0.01, 0.005)]
    for i, (pts, pl) in enumerate([(SQUARE, planes[0]), (L_ROOM, planes[1]), (HEX, planes[2]),
                                   (FAR, (40.0, 0.0, -1e-5)), (ARROW, planes[3]),
                                   (shift(L_ROOM, -250.75, 1830.5), planes[1]),
                                   (L_ROOM[::-1], planes[2])]):
        args = [w.r(a) for a in (*pl, *flat(pts))]
        m = mpa(args)
        mp_pts = pairs(m[3:])
        p32 = pairs(args[3:])
        z0, gx, gy = args[:3]
        xp = x_polygon(p32)
        x = xp[0] * (z0 + gx * xp[3] + gy * xp[4])
        w.case(("polygon_volume_under_plane", f"v{i}"), args,
               [fo.plane_volume(mp_pts, *m[:3])], w.m.plane_volume(p32, *args[:3]), [x],
               [fo.plane_volume_s(mp_pts, *m[:3])])
    w.errors("polygon_volume_under_plane",
             [([0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0], "vertices"),
              ([math.nan, 0.0, 0.0, *flat(SQUARE)], "z0"),
              ([0.0, math.inf, 0.0, *flat(SQUARE)], "gx"),
              ([0.0, 0.0, -math.inf, *flat(SQUARE)], "gy"),
              ([0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0], "vertices")])


# ---- volumes -------------------------------------------------------------------------------


def gen_volume(w: Writer) -> None:
    """Rows of the five volume functions."""
    for i, raw in enumerate([(10.0, 12.5, 16.0, 20.0), (0.0, 4.0, 0.0, 3.0),
                             (25.5, 25.5, 25.5, 100.0), (1e-30, 2e-30, 3e-30, 1.0),
                             (1e30, 1e30, 1e30, 1e10), (7.25, 3.0, 0.0, 12.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        a1, am, a2, length = args
        w.case(("prismoidal_volume", f"p{i}"), args, [fo.prismoidal(*m)],
               w.m.prismoidal(*args), [length * (a1 + 4 * am + a2) / 6], [fo.prismoidal_s(*m)])
    w.errors("prismoidal_volume", [([-1.0, 1.0, 1.0, 1.0], "a1"), ([1.0, math.nan, 1.0, 1.0], "am"),
                                   ([1.0, 1.0, math.inf, 1.0], "a2"),
                                   ([1.0, 1.0, 1.0, 0.0], "length")])
    for i, raw in enumerate([(10.0, 16.0, 20.0), (0.0, 4.0, 3.0), (12.75, 0.0, 15.0),
                             (1e30, 3e30, 1e10), (0.1, 0.2, 0.3)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("average_end_area_volume", f"e{i}"), args, [fo.average_end(*m)],
               w.m.average_end(*args), [args[2] * (args[0] + args[1]) / 2],
               [fo.average_end_s(*m)])
    w.errors("average_end_area_volume", [([-1.0, 1.0, 1.0], "a1"), ([1.0, math.nan, 1.0], "a2"),
                                         ([1.0, 1.0, -2.0], "length")])
    for i, raw in enumerate([(16.0, 4.0, 3.0), (9.0, 0.0, 6.0), (2.0, 2.0, 1.5), (1e30, 1e20, 1e10),
                             (0.3, 1.7, 2.2), (1e-30, 1e-20, 1.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        a1, a2, h = args
        w.case(("frustum_volume", f"f{i}"), args, [fo.frustum(*m)], w.m.frustum(*args),
               [h * (a1 + a2 + math.sqrt(a1 * a2)) / 3], [fo.frustum_s(*m)])
    w.errors("frustum_volume", [([-1.0, 1.0, 1.0], "a1"), ([1.0, math.inf, 1.0], "a2"),
                                ([1.0, 1.0, 0.0], "height")])
    for i, raw in enumerate([(1.0, 0.5, 2.0), (0.3, 0.3, 3.0), (2.0, 0.0, 6.0), (1e15, 1e15, 1e10),
                             (0.0, 0.0, 1.0), (0.45, 0.6, 0.9)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        r1, r2, h = args
        w.case(("cone_frustum_volume", f"c{i}"), args, [fo.cone_frustum(*m)],
               w.m.cone_frustum(*args), [math.pi * h * (r1 * r1 + r1 * r2 + r2 * r2) / 3],
               [fo.cone_frustum_s(*m)])
    w.errors("cone_frustum_volume", [([-1.0, 1.0, 1.0], "r1"), ([1.0, math.nan, 1.0], "r2"),
                                     ([1.0, 1.0, math.inf], "height")])
    for i, raw in enumerate([(5.0, 1.0), (5.0, 5.0), (5.0, 10.0), (12.5, 0.0), (1e-3, 1e-9),
                             (1e15, 2e15), (7.0, 13.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        r, h = args
        w.case(("spherical_cap_volume", f"s{i}"), args, [fo.cap(*m)], w.m.cap(*args),
               [math.pi * h * h * (3 * r - h) / 3], [fo.cap_s(*m)])
    w.errors("spherical_cap_volume", [([0.0, 1.0], "radius"), ([1.0, -0.5], "height"),
                                      ([1.0, 2.5], "height"), ([1.0, math.nan], "height")])


# ---- roofs ---------------------------------------------------------------------------------


def gen_roof(w: Writer) -> None:
    """Rows of hip_valley, roof_surface_area, gable_end_area."""
    for i, raw in enumerate([(1.0, 0.5, 0.5), (2.4, 0.5, 0.75), (3.0, 1.0, 1.0),
                             (1.0, 1e-3, 1e3), (5.0, 1 / 3, 1.5), (1e-20, 1.0, 1.0),
                             (1e30, 1e-10, 1.0), (1.75, 7 / 12, 9 / 12)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        rise, pa, pb = args
        ra, rb = rise / pa, rise / pb
        plan = math.sqrt(ra * ra + rb * rb)
        x = [plan, math.sqrt(plan * plan + rise * rise), rise / plan, math.atan(pb / pa),
             math.acos(1 / math.sqrt((1 + pa * pa) * (1 + pb * pb)))]
        w.case(("hip_valley", f"h{i}"), args, fo.hip_valley(*m), w.m.hip_valley(*args), x,
               fo.hip_valley_s(*m))
    w.errors("hip_valley", [([0.0, 1.0, 1.0], "rise"), ([1.0, 0.0, 1.0], "pitch_a"),
                            ([1.0, 1.0, math.nan], "pitch_b"), ([1.0, -1.0, 1.0], "pitch_a")])
    for i, raw in enumerate([(120.0, 0.5), (1e30, 1e10), (55.5, 0.0), (1.0, 1e-8), (88.0, 1.25)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("roof_surface_area", f"a{i}"), args, [fo.roof_area(*m)], w.m.roof_area(*args),
               [args[0] * math.sqrt(1 + args[1] ** 2)], [fo.roof_area_s(*m)])
    w.errors("roof_surface_area", [([0.0, 1.0], "plan_area"), ([1.0, -0.5], "pitch"),
                                   ([math.nan, 1.0], "plan_area")])
    for i, raw in enumerate([(8.0, 0.5), (10.5, 0.75), (1e20, 1.0), (7.3, 1e-3), (0.9, 2.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        w.case(("gable_end_area", f"g{i}"), args, [fo.gable(*m)], w.m.gable(*args),
               [args[0] ** 2 * args[1] / 4], [fo.gable_s(*m)])
    w.errors("gable_end_area", [([0.0, 1.0], "span"), ([1.0, -1.0], "pitch"),
                                ([1.0, math.inf], "pitch")])


# ---- sun shading ---------------------------------------------------------------------------


def x_shadow(args: list[float]) -> list[float]:
    """Return route X of shadow_angles: math.remainder for the wrap, atan of the ratio."""
    alt, az, waz = args
    g = math.remainder(az - waz, 2 * math.pi)
    c = math.cos(g)
    v = math.atan(math.tan(alt) / c) if c > 0 and abs(alt) < HALF_PI else math.nan
    return [g, v, 1.0 if alt > 0 and c > 0 else 0.0]


def gen_shade(w: Writer) -> None:
    """Rows of shadow_angles, overhang_shade, overhang_projection, fin_shade."""
    n = 0
    for alt in [0.1, 0.5, 1.2, 1.5, -0.2]:
        for az, waz in [(2.5, 3.14), (4.0, 3.14), (0.3, 6.0), (6.2, 0.1), (-1.0, 5.5),
                        (2.0, 2.0), (-6.2, 6.2), (1.0, 4.0)]:
            args = [w.r(alt), w.r(az), w.r(waz)]
            m = mpa(args)
            w.case(("shadow_angles", f"s{n}"), args, fo.shadow_angles(*m),
                   w.m.shadow_angles(*args), x_shadow(args), fo.shadow_angles_s(*m),
                   exact=(2,))
            n += 1
    w.errors("shadow_angles", [([2.0, 1.0, 1.0], "altitude"), ([0.5, 7.0, 1.0], "azimuth"),
                               ([0.5, 1.0, math.nan], "wall_azimuth"),
                               ([math.inf, 1.0, 1.0], "altitude")])
    for i, raw in enumerate([(0.6, 0.2, 1.5, 0.9), (0.6, 0.2, 1.5, 0.1), (2.0, 0.0, 1.0, 1.2),
                             (0.45, 0.3, 1.2, 1.0), (1e-3, 0.0, 1.0, 1.5707), (0.9, 0.15, 2.1, 0.7),
                             (0.5, 0.0, 0.8, 0.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        p, gap, h, va = args
        x = min(max((p * math.tan(va) - gap) / h, 0.0), 1.0)
        w.case(("overhang_shade", f"o{i}"), args, [fo.overhang(*m)], w.m.overhang(*args), [x],
               [fo.overhang_s(*m)])
    w.errors("overhang_shade", [([0.0, 0.2, 1.5, 0.9], "projection"),
                                ([0.6, -0.2, 1.5, 0.9], "gap"), ([0.6, 0.2, 0.0, 0.9], "height"),
                                ([0.6, 0.2, 1.5, HALF_PI], "vertical_angle"),
                                ([0.6, 0.2, 1.5, -0.1], "vertical_angle")])
    for i, raw in enumerate([(0.2, 1.5, 0.9, 1.0), (0.0, 1.0, 0.5, 0.0), (0.3, 1.2, 1.0, 0.5),
                             (0.1, 2.0, 1.5, 0.25), (0.25, 1.4, 1e-3, 1.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        gap, h, va, frac = args
        w.case(("overhang_projection", f"q{i}"), args, [fo.overhang_projection(*m)],
               w.m.overhang_projection(*args), [(gap + frac * h) / math.tan(va)],
               [fo.overhang_projection_s(*m)])
    w.errors("overhang_projection", [([0.2, 1.5, 0.0, 1.0], "vertical_angle"),
                                     ([0.2, 1.5, 0.9, 1.5], "fraction"),
                                     ([0.2, 0.0, 0.9, 1.0], "height"),
                                     ([-0.1, 1.5, 0.9, 1.0], "gap")])
    for i, raw in enumerate([(0.4, 0.1, 1.2, 0.7), (0.4, 0.1, 1.2, -0.7), (0.4, 0.1, 1.2, 0.1),
                             (2.0, 0.0, 1.0, 1.3), (0.3, 0.05, 0.9, 1.0), (0.3, 0.0, 0.9, 0.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        p, gap, wd, ha = args
        x = min(max((p * abs(math.tan(ha)) - gap) / wd, 0.0), 1.0)
        w.case(("fin_shade", f"f{i}"), args, [fo.fin(*m)], w.m.fin_shade(*args), [x],
               [fo.fin_s(*m)])
    w.errors("fin_shade", [([0.4, 0.1, 1.2, 1.6], "horizontal_angle"),
                           ([0.4, 0.1, -1.0, 0.7], "width"), ([math.nan, 0.1, 1.2, 0.7],
                                                              "projection"),
                           ([0.4, 0.1, 1.2, -HALF_PI], "horizontal_angle")])


# ---- circular arcs -------------------------------------------------------------------------


def x_arc(r: float, ang: float, c: float, h: float) -> list[float]:
    """Return route X: float64 plain forms (theta - sin theta without the series)."""
    return [r, ang, c, h, r * ang, r * r * (ang - math.sin(ang)) / 2]


def gen_arc(w: Writer) -> None:
    """Rows of arc_from_chord_rise and arc_from_radius_angle."""
    for i, raw in enumerate([(4.0, 0.5), (4.0, 2.0), (4.0, 3.0), (10.0, 1e-6), (1.0, 1e-12),
                             (3.6, 0.9), (1e30, 1.0), (2.0, 0.267949192431123), (6.0, 1e-3),
                             (0.8, 5.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        c, h = args
        a = c / 2
        r = (a * a + h * h) / (2 * h)
        w.case(("arc_from_chord_rise", f"c{i}"), args, fo.arc_chord_rise(*m),
               w.m.arc_chord_rise(*args), x_arc(r, 2 * math.atan2(a, r - h), c, h),
               fo.arc_chord_rise_s(*m))
    w.errors("arc_from_chord_rise", [([0.0, 1.0], "chord"), ([1.0, math.nan], "rise"),
                                     ([1.0, -1.0], "rise"), ([math.inf, 1.0], "chord")])
    for i, raw in enumerate([(5.0, 0.3), (5.0, math.pi), (5.0, 6.2), (2.0, 1e-8), (1.0, 1.0),
                             (1.0, 0.999), (1e20, 1e-5), (3.5, 2.0), (0.25, 4.5)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        r, ang = args
        w.case(("arc_from_radius_angle", f"a{i}"), args, fo.arc_radius_angle(*m),
               w.m.arc_radius_angle(*args),
               x_arc(r, ang, 2 * r * math.sin(ang / 2), r * (1 - math.cos(ang / 2))),
               fo.arc_radius_angle_s(*m))
    w.errors("arc_from_radius_angle", [([0.0, 1.0], "radius"), ([1.0, 0.0], "angle"),
                                       ([1.0, 6.3], "angle"), ([1.0, math.nan], "angle")])


# ---- files ---------------------------------------------------------------------------------


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs "
         f"rounded to {name}"),
        ("# columns: function method case args index error o scale k x. args: the comma list "
         "of the inputs of the row, in the order of the signature (a vertex slice is x0,y0,x1,"
         "y1,...). index: the component of the result (0 for a scalar result; the field order "
         "of a result struct; a count or a flag is a whole number, a flag 1 for true)."),
        (f"# error: '-' or the Error variant (InvalidInput:<name>, NotFinite). o: route O, mpmath "
         f"{mp.__version__} at {fo.DPS} digits, as the nearest float64. scale: |o| (1 for 0)."),
        ("# check: |y - o| <= k * eps * scale (eps of the type). k: the smallest power of two "
         ">= 4 * (error of the float mirror tools/oracle/mirror.py in units of eps * scale), at "
         "least 16. Counts and flags: the mirror gives the oracle value exactly."),
        ("# x (route X): numpy and math float64 of the plain forms; check "
         "|y - x| <= k * eps * scale + |x - o|; '-': none or dropped (|x - o| > 1e-6 of "
         "scale + |o|)"),
        (f"# largest difference of routes O and S (units of scale): {w.os_diff:.2e} over "
         f"{w.os_rows} values"),
        f"# largest error of the float mirror per function (eps * scale): {worst}",
        f"# x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    FIX.mkdir(parents=True, exist_ok=True)
    files = []
    for dtype, fname in [(np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")]:
        w = Writer(dtype)
        for part in (gen_pitch, gen_stair, gen_ramp, gen_polygon, gen_volume, gen_roof,
                     gen_shade, gen_arc):
            part(w)
        path = FIX / fname
        write_file(w, path, args.date)
        files.append((path, len(w.rows)))
        print(f"{fname}: {len(w.rows)} rows; O-S {w.os_diff:.2e}; x dropped {w.x_dropped}")
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for path, rows in files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {rows}  {path.relative_to(ROOT)}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
