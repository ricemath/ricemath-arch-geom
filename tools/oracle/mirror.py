"""Float mirror of the stated methods in numpy float64 or float32.

The generator runs each method of the seed code and of the stub docs in the float type and
measures its error against route O. The tolerance factor k of a fixture row is the smallest
power of two at least 4 times that error (in units of eps * scale), and at least 16. The mirror
uses the C library of the host (through numpy) for sin, cos, tan, atan, atan2 and hypot; the
crate uses libm; the factor 4 covers the difference. The mirror is not route X and not route O.
A method that gives an error in the crate gives None here (the generator writes an error row
only from route O and checks that the mirror agrees).
"""

from __future__ import annotations

import math

import numpy as np

MAX_COUNT = 16_777_216.0
SERIES_TERMS = 12


class Mirror:
    """The methods in one float type."""

    def __init__(self, dtype: type) -> None:
        """Bind the float type (np.float64 or np.float32)."""
        self.f = dtype
        self.pi = dtype(math.pi)
        self.tau = dtype(2 * math.pi)
        self.eps = dtype(np.finfo(dtype).eps)

    def fin(self, vals: list) -> list | None:
        """Return the values when all are finite, else None (the crate gives NotFinite)."""
        return vals if all(np.isfinite(v) for v in vals) else None

    # ---- pitch (seed) ----------------------------------------------------------------------

    def pitch_angle(self, rise: float, run: float) -> list | None:
        """Return [atan2(rise, run)]."""
        f = self.f
        return self.fin([np.arctan2(f(rise), f(run))])

    def pitch_from_angle(self, angle: float) -> list | None:
        """Return [tan(angle)]."""
        return self.fin([np.tan(self.f(angle))])

    def slope_factor(self, p: float) -> list | None:
        """Return [hypot(1, p)]."""
        f = self.f
        return self.fin([np.hypot(f(1), f(p))])

    def rafter_length(self, run: float, p: float) -> list | None:
        """Return [run * hypot(1, p)]."""
        f = self.f
        return self.fin([f(run) * np.hypot(f(1), f(p))])

    # ---- stairs and ramps ------------------------------------------------------------------

    def count(self, total: np.floating, step: np.floating) -> np.floating | None:
        """Return max(ceil(total / step), 1), or None above MAX_COUNT."""
        n = max(np.ceil(total / step), self.f(1))
        return n if n <= MAX_COUNT else None

    def stair_layout(self, total: float, max_riser: float, tread: float) -> list | None:
        """Return the stair layout by the method of the stub doc of src/stair.rs."""
        f = self.f
        total, max_riser, tread = f(total), f(max_riser), f(tread)
        n = self.count(total, max_riser)
        if n is None:
            return None
        r = total / n
        t = n - f(1)
        return self.fin([n, r, t, t * tread, np.arctan2(r, tread), t * np.hypot(r, tread),
                         f(2) * r + tread])

    def stair_check(self, args: list) -> list:
        """Return the check flags as 0 / 1."""
        f = self.f
        r, t, r0, r1, t0, t1, s0, s1 = (f(v) for v in args)
        s = f(2) * r + t
        a = [float(r0 <= r <= r1), float(t0 <= t <= t1), float(s0 <= s <= s1)]
        return [*a, min(a)]

    def ramp_layout(self, total: float, slope: float, max_rise: float,
                    landing: float) -> list | None:
        """Return the ramp layout by the method of the stub doc of src/ramp.rs."""
        f = self.f
        total, slope, max_rise, landing = f(total), f(slope), f(max_rise), f(landing)
        n = self.count(total, max_rise)
        if n is None:
            return None
        h = total / n
        run = h / slope
        return self.fin([n, h, run, np.hypot(run, h), n * run + (n - f(1)) * landing,
                         np.arctan(slope)])

    def ramp_check(self, args: list) -> list:
        """Return the check flags as 0 / 1."""
        f = self.f
        rise, run, slope, max_rise = (f(v) for v in args)
        a = [float(rise / run <= slope), float(rise <= max_rise)]
        return [*a, min(a)]

    # ---- polygons --------------------------------------------------------------------------

    def sums(self, pts: list) -> tuple:
        """Return the sums (s2, sx, sy, per) about the first vertex and the first vertex."""
        f = self.f
        p = [(f(x), f(y)) for x, y in pts]
        ox, oy = p[0]
        s2 = sx = sy = per = f(0)
        n = len(p)
        for i in range(n):
            ax, ay = p[i][0] - ox, p[i][1] - oy
            bx, by = p[(i + 1) % n][0] - ox, p[(i + 1) % n][1] - oy
            c = ax * by - bx * ay
            s2 = s2 + c
            sx = sx + (ax + bx) * c
            sy = sy + (ay + by) * c
            per = per + np.hypot(p[(i + 1) % n][0] - p[i][0], p[(i + 1) % n][1] - p[i][1])
        return s2, sx, sy, per, ox, oy

    def polygon(self, pts: list) -> list | None:
        """Return [area, signed_area, perimeter, cx, cy] by the method of src/polygon.rs."""
        f = self.f
        s2, sx, sy, per, ox, oy = self.sums(pts)
        if s2 == 0:
            return []
        signed = s2 * f(0.5)
        t = f(3) * s2
        return self.fin([abs(signed), signed, per, ox + sx / t, oy + sy / t])

    def plane_volume(self, pts: list, z0: float, gx: float, gy: float) -> list | None:
        """Return [volume] by the method of src/polygon.rs."""
        f = self.f
        z0, gx, gy = f(z0), f(gx), f(gy)
        s2, sx, sy, _, ox, oy = self.sums(pts)
        if s2 == 0:
            return []
        t = f(3) * s2
        zc = ((z0 + gx * ox) + gy * oy) + (gx * (sx / t) + gy * (sy / t))
        return self.fin([abs(s2 * f(0.5)) * zc])

    # ---- volumes ---------------------------------------------------------------------------

    def prismoidal(self, a1: float, am: float, a2: float, length: float) -> list | None:
        """Return [(a1 + 4 am + a2) * (length / 6)]."""
        f = self.f
        return self.fin([(f(a1) + f(4) * f(am) + f(a2)) * (f(length) / f(6))])

    def average_end(self, a1: float, a2: float, length: float) -> list | None:
        """Return [(a1 + a2) * 0.5 * length]."""
        f = self.f
        return self.fin([(f(a1) + f(a2)) * f(0.5) * f(length)])

    def frustum(self, a1: float, a2: float, h: float) -> list | None:
        """Return [(a1 + a2 + sqrt(a1) sqrt(a2)) * (h / 3)]."""
        f = self.f
        a1, a2 = f(a1), f(a2)
        return self.fin([(a1 + a2 + np.sqrt(a1) * np.sqrt(a2)) * (f(h) / f(3))])

    def cone_frustum(self, r1: float, r2: float, h: float) -> list | None:
        """Return [(r1 r1 + r1 r2 + r2 r2) * (h / 3) * pi]."""
        f = self.f
        r1, r2 = f(r1), f(r2)
        return self.fin([(r1 * r1 + r1 * r2 + r2 * r2) * (f(h) / f(3)) * self.pi])

    def cap(self, r: float, h: float) -> list | None:
        """Return [pi * (h h) * (r - h / 3)]."""
        f = self.f
        r, h = f(r), f(h)
        return self.fin([self.pi * (h * h) * (r - h / f(3))])

    # ---- roofs -----------------------------------------------------------------------------

    def hip_valley(self, rise: float, pa: float, pb: float) -> list | None:
        """Return the hip or valley by the method of the stub doc of src/roof.rs."""
        f = self.f
        rise, pa, pb = f(rise), f(pa), f(pb)
        ra, rb = rise / pa, rise / pb
        plan = np.hypot(ra, rb)
        return self.fin([plan, np.hypot(plan, rise), rise / plan, np.arctan2(pb, pa),
                         np.arctan(np.hypot(np.hypot(pa, pb), pa * pb))])

    def roof_area(self, plan: float, p: float) -> list | None:
        """Return [plan * hypot(1, p)]."""
        f = self.f
        return self.fin([f(plan) * np.hypot(f(1), f(p))])

    def gable(self, span: float, p: float) -> list | None:
        """Return [a * a * p] with a = span / 2."""
        f = self.f
        a = f(span) * f(0.5)
        return self.fin([a * a * f(p)])

    # ---- sun shading -----------------------------------------------------------------------

    def shadow_angles(self, alt: float, az: float, waz: float) -> list | None:
        """Return [horizontal, vertical, facing] by the method of src/shade.rs."""
        f = self.f
        alt = f(alt)
        d = f(az) - f(waz)
        for _ in range(2):
            if d > self.pi:
                d = d - self.tau
        for _ in range(2):
            if d <= -self.pi:
                d = d + self.tau
        cd = np.cos(d)
        v = np.arctan2(np.sin(alt), np.cos(alt) * cd)
        return [d, v, f(1) if alt > 0 and cd > 0 else f(0)]

    def clamp(self, v: np.floating) -> np.floating:
        """Return max(v, 0) then min(., 1)."""
        f = self.f
        v = v if v > 0 else f(0)
        return v if v < 1 else f(1)

    def overhang(self, p: float, gap: float, h: float, va: float) -> list | None:
        """Return [clamp((p tan(va) - gap) / h)]."""
        f = self.f
        return self.fin([self.clamp((f(p) * np.tan(f(va)) - f(gap)) / f(h))])

    def overhang_projection(self, gap: float, h: float, va: float,
                            frac: float) -> list | None:
        """Return [(gap + frac h) / tan(va)]."""
        f = self.f
        return self.fin([(f(gap) + f(frac) * f(h)) / np.tan(f(va))])

    def fin_shade(self, p: float, gap: float, w: float, ha: float) -> list | None:
        """Return [clamp((p |tan(ha)| - gap) / w)]."""
        f = self.f
        return self.fin([self.clamp((f(p) * abs(np.tan(f(ha))) - f(gap)) / f(w))])

    # ---- circular arcs ---------------------------------------------------------------------

    def seg(self, a: np.floating) -> np.floating:
        """Return angle - sin(angle) by the method of src/arc.rs."""
        f = self.f
        if a < 1:
            q = a * a
            t = a * q / f(6)
            s = t
            for k in range(1, SERIES_TERMS + 1):
                t = -t * q / f((2 * k + 2) * (2 * k + 3))
                s = s + t
                if abs(t) <= self.eps * abs(s):
                    break
            return s
        return a - np.sin(a)

    def arc_chord_rise(self, c: float, h: float) -> list | None:
        """Return the arc by the method of the stub doc of src/arc.rs."""
        f = self.f
        c, h = f(c), f(h)
        a = c * f(0.5)
        r = (a * (a / h) + h) * f(0.5)
        ang = f(4) * np.arctan(h / a)
        return self.fin([r, ang, c, h, r * ang, ((r * self.seg(ang)) * r) * f(0.5)])

    def arc_radius_angle(self, r: float, ang: float) -> list | None:
        """Return the arc by the method of the stub doc of src/arc.rs."""
        f = self.f
        r, ang = f(r), f(ang)
        s4 = np.sin(ang * f(0.25))
        c = f(2) * r * np.sin(ang * f(0.5))
        h = f(2) * r * s4 * s4
        return self.fin([r, ang, c, h, r * ang, ((r * self.seg(ang)) * r) * f(0.5)])
