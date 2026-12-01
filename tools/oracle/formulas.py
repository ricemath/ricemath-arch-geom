"""Route O and route S of the fixtures: mpmath at DPS digits.

Route O evaluates the stated formula of each function in mpmath with the inputs as exact
numbers. Route S is a second, independent calculation: another closed form (asin in place of
atan2, sin / cos in place of tan), a search for a count in place of the ceiling, Green's theorem
by mpmath.quad along each edge of a polygon, mpmath.quad of the cross-section area along a
solid, vectors and cross products of the plane normals of a roof and of the sun ray, mpmath.quad
of the height of a circular segment. The generator stops when the two routes differ by more
than the stated agreement. No route calls the code of the crate.
"""

from __future__ import annotations

import mpmath as mp

DPS = 60
mp.mp.dps = DPS


def mpf(v: float) -> mp.mpf:
    """Return the exact value of a float as an mpmath number."""
    return mp.mpf(v)


def high(fn: object) -> object:
    """Run a closed-form route S at 3 DPS digits (it may lose digits near a pole)."""
    def run(*args: mp.mpf) -> object:
        with mp.workdps(3 * DPS):
            out = fn(*args)
        return [+v for v in out] if isinstance(out, list) else +out
    run.__doc__ = fn.__doc__
    return run


# ---- pitch (seed) --------------------------------------------------------------------------


def pitch_angle(rise: mp.mpf, run: mp.mpf) -> mp.mpf:
    """Route O: atan2(rise, run)."""
    return mp.atan2(rise, run)


@high
def pitch_angle_s(rise: mp.mpf, run: mp.mpf) -> mp.mpf:
    """Route S: asin(rise / hypot(rise, run))."""
    return mp.asin(rise / mp.sqrt(rise * rise + run * run))


def pitch_from_angle(angle: mp.mpf) -> mp.mpf:
    """Route O: tan(angle)."""
    return mp.tan(angle)


@high
def pitch_from_angle_s(angle: mp.mpf) -> mp.mpf:
    """Route S: sin(angle) / cos(angle)."""
    return mp.sin(angle) / mp.cos(angle)


def slope_factor(p: mp.mpf) -> mp.mpf:
    """Route O: sqrt(1 + p^2)."""
    return mp.sqrt(1 + p * p)


@high
def slope_factor_s(p: mp.mpf) -> mp.mpf:
    """Route S: 1 / cos(atan(p))."""
    return 1 / mp.cos(mp.atan(p))


def rafter_length(run: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route O: run sqrt(1 + p^2)."""
    return run * mp.sqrt(1 + p * p)


@high
def rafter_length_s(run: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S: the distance from (0, 0) to (run, run p)."""
    return mp.sqrt(run * run + (run * p) ** 2)


# ---- stairs and ramps ----------------------------------------------------------------------


def count_ceil(total: mp.mpf, step: mp.mpf) -> int:
    """Route O: max(ceil(total / step), 1)."""
    return max(int(mp.ceil(total / step)), 1)


def count_search(total: mp.mpf, step: mp.mpf) -> int:
    """Route S: the smallest n >= 1 with total / n <= step (a search from below)."""
    n = max(int(mp.floor(total / step)) - 2, 1)
    while total / n > step:
        n += 1
    return n


def stair_layout(total: mp.mpf, max_riser: mp.mpf, tread: mp.mpf) -> list:
    """Route O: [risers, riser, treads, total_run, angle, nosing_line, step_sum]."""
    n = count_ceil(total, max_riser)
    r = total / n
    t = n - 1
    return [mp.mpf(n), r, mp.mpf(t), t * tread, mp.atan2(r, tread),
            t * mp.sqrt(r * r + tread * tread), 2 * r + tread]


@high
def stair_layout_s(total: mp.mpf, max_riser: mp.mpf, tread: mp.mpf) -> list:
    """Route S: the count by search, the angle by asin, the nosing line by its end points."""
    n = count_search(total, max_riser)
    r = total / n
    t = n - 1
    run = tread * t
    hyp = mp.sqrt(r * r + tread * tread)
    return [mp.mpf(n), r, mp.mpf(t), run, mp.asin(r / hyp), mp.sqrt(run**2 + (t * r) ** 2),
            r + r + tread]


def within(v: mp.mpf, lo: mp.mpf, hi: mp.mpf) -> int:
    """Return 1 when lo <= v <= hi, else 0."""
    return 1 if lo <= v <= hi else 0


def stair_check(args: list) -> list:
    """Route O: [riser_ok, tread_ok, step_sum_ok, all_ok]."""
    r, t, r0, r1, t0, t1, s0, s1 = args
    a = [within(r, r0, r1), within(t, t0, t1), within(2 * r + t, s0, s1)]
    return [*a, min(a)]


def stair_check_s(args: list) -> list:
    """Route S: the signs of the products (v - lo) (hi - v)."""
    r, t, r0, r1, t0, t1, s0, s1 = args
    s = r + r + t
    a = [1 if (v - lo) >= 0 and (hi - v) >= 0 else 0
         for v, lo, hi in ((r, r0, r1), (t, t0, t1), (s, s0, s1))]
    return [*a, 1 if sum(a) == 3 else 0]


def ramp_layout(total: mp.mpf, slope: mp.mpf, max_rise: mp.mpf, landing: mp.mpf) -> list:
    """Route O: [runs, run_rise, run_length, slope_length, total_length, angle]."""
    n = count_ceil(total, max_rise)
    h = total / n
    run = h / slope
    return [mp.mpf(n), h, run, mp.sqrt(run * run + h * h), n * run + (n - 1) * landing,
            mp.atan(slope)]


@high
def ramp_layout_s(total: mp.mpf, slope: mp.mpf, max_rise: mp.mpf, landing: mp.mpf) -> list:
    """Route S: the count by search, the slope length by sec, the angle by asin."""
    n = count_search(total, max_rise)
    h = total / n
    run = h / slope
    ang = mp.asin(slope / mp.sqrt(1 + slope * slope))
    return [mp.mpf(n), h, run, run / mp.cos(ang), (total / slope) + (n - 1) * landing, ang]


def ramp_check(args: list) -> list:
    """Route O: [slope_ok, rise_ok, all_ok]."""
    rise, run, slope, max_rise = args
    a = [1 if rise / run <= slope else 0, 1 if rise <= max_rise else 0]
    return [*a, min(a)]


def ramp_check_s(args: list) -> list:
    """Route S: the slope test as rise <= slope * run (exact numbers)."""
    rise, run, slope, max_rise = args
    a = [1 if rise <= slope * run else 0, 1 if max_rise - rise >= 0 else 0]
    return [*a, 1 if sum(a) == 2 else 0]


# ---- polygons ------------------------------------------------------------------------------


def polygon(pts: list) -> list:
    """Route O: [area, signed_area, perimeter, cx, cy] by the shoelace sums about (0, 0)."""
    n = len(pts)
    s2 = sx = sy = per = mp.mpf(0)
    for i in range(n):
        ax, ay = pts[i]
        bx, by = pts[(i + 1) % n]
        c = ax * by - bx * ay
        s2 += c
        sx += (ax + bx) * c
        sy += (ay + by) * c
        per += mp.sqrt((bx - ax) ** 2 + (by - ay) ** 2)
    if s2 == 0:
        return []
    return [abs(s2) / 2, s2 / 2, per, sx / (3 * s2), sy / (3 * s2)]


def polygon_s(pts: list) -> list:
    """Route S: Green's theorem, mpmath.quad of x dy, x^2 / 2 dy, -y^2 / 2 dx along each edge."""
    n = len(pts)
    a = mx = my = per = mp.mpf(0)
    for i in range(n):
        ax, ay = pts[i]
        bx, by = pts[(i + 1) % n]
        dx, dy = bx - ax, by - ay
        a += mp.quad(lambda t, ax=ax, dx=dx, dy=dy: (ax + t * dx) * dy, [0, 1])
        mx += mp.quad(lambda t, ax=ax, dx=dx, dy=dy: (ax + t * dx) ** 2 / 2 * dy, [0, 1])
        my += mp.quad(lambda t, ay=ay, dx=dx, dy=dy: -((ay + t * dy) ** 2) / 2 * dx, [0, 1])
        per += mp.quad(lambda _t, dx=dx, dy=dy: mp.sqrt(dx * dx + dy * dy), [0, 1])
    if a == 0:
        return []
    return [abs(a), a, per, mx / a, my / a]


def plane_volume(pts: list, z0: mp.mpf, gx: mp.mpf, gy: mp.mpf) -> mp.mpf:
    """Route O: area (z0 + gx cx + gy cy)."""
    area, _, _, cx, cy = polygon(pts)
    return area * (z0 + gx * cx + gy * cy)


def plane_volume_s(pts: list, z0: mp.mpf, gx: mp.mpf, gy: mp.mpf) -> mp.mpf:
    """Route S: Green's theorem, mpmath.quad of (z0 x + gx x^2 / 2 + gy x y) dy along the edges."""
    n = len(pts)
    v = mp.mpf(0)
    signed = mp.mpf(0)
    for i in range(n):
        ax, ay = pts[i]
        bx, by = pts[(i + 1) % n]
        dx, dy = bx - ax, by - ay

        def f(t: mp.mpf, ax: mp.mpf = ax, ay: mp.mpf = ay, dx: mp.mpf = dx,
              dy: mp.mpf = dy) -> mp.mpf:
            x, y = ax + t * dx, ay + t * dy
            return (z0 * x + gx * x * x / 2 + gy * x * y) * dy
        v += mp.quad(f, [0, 1])
        signed += (ax * by - bx * ay) / 2
    return v if signed > 0 else -v


# ---- volumes -------------------------------------------------------------------------------


def prismoidal(a1: mp.mpf, am: mp.mpf, a2: mp.mpf, length: mp.mpf) -> mp.mpf:
    """Route O: L (A1 + 4 Am + A2) / 6."""
    return length * (a1 + 4 * am + a2) / 6


def prismoidal_s(a1: mp.mpf, am: mp.mpf, a2: mp.mpf, length: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the quadratic area through (0, A1), (L/2, Am), (L, A2)."""
    def area(z: mp.mpf) -> mp.mpf:
        u = z / length
        return a1 * (1 - u) * (1 - 2 * u) + am * 4 * u * (1 - u) + a2 * u * (2 * u - 1)
    return mp.quad(area, [0, length])


def average_end(a1: mp.mpf, a2: mp.mpf, length: mp.mpf) -> mp.mpf:
    """Route O: L (A1 + A2) / 2."""
    return length * (a1 + a2) / 2


def average_end_s(a1: mp.mpf, a2: mp.mpf, length: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the linear area."""
    return mp.quad(lambda z: a1 + (a2 - a1) * z / length, [0, length])


def frustum(a1: mp.mpf, a2: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route O: h (A1 + A2 + sqrt(A1 A2)) / 3."""
    return h * (a1 + a2 + mp.sqrt(a1 * a2)) / 3


def frustum_s(a1: mp.mpf, a2: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the area of similar sections, (sqrt(A1) + z k)^2."""
    s1, s2 = mp.sqrt(a1), mp.sqrt(a2)
    return mp.quad(lambda z: (s1 + (s2 - s1) * z / h) ** 2, [0, h])


def cone_frustum(r1: mp.mpf, r2: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route O: pi h (r1^2 + r1 r2 + r2^2) / 3."""
    return mp.pi * h * (r1 * r1 + r1 * r2 + r2 * r2) / 3


def cone_frustum_s(r1: mp.mpf, r2: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the disc areas."""
    return mp.quad(lambda z: mp.pi * (r1 + (r2 - r1) * z / h) ** 2, [0, h])


def cap(r: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route O: pi h^2 (3 r - h) / 3."""
    return mp.pi * h * h * (3 * r - h) / 3


def cap_s(r: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the disc areas pi (r^2 - z^2) from r - h to r."""
    return mp.quad(lambda z: mp.pi * (r * r - z * z), [r - h, r])


# ---- roofs ---------------------------------------------------------------------------------


def hip_valley(rise: mp.mpf, pa: mp.mpf, pb: mp.mpf) -> list:
    """Route O: [plan_length, length, pitch, plan_angle, dihedral]."""
    ra, rb = rise / pa, rise / pb
    plan = mp.sqrt(ra * ra + rb * rb)
    return [plan, mp.sqrt(plan * plan + rise * rise), rise / plan, mp.atan2(pb, pa),
            mp.atan(mp.sqrt(pa * pa + pb * pb + (pa * pb) ** 2))]


@high
def hip_valley_s(rise: mp.mpf, pa: mp.mpf, pb: mp.mpf) -> list:
    """Route S: the planes z = pa y and z = pb x; their normals and the cross product."""
    na = mp.matrix([0, -pa, 1])
    nb = mp.matrix([-pb, 0, 1])
    d = mp.matrix([na[1] * nb[2] - na[2] * nb[1], na[2] * nb[0] - na[0] * nb[2],
                   na[0] * nb[1] - na[1] * nb[0]])
    t = rise / d[2]
    px, py = d[0] * t, d[1] * t
    plan = mp.sqrt(px * px + py * py)
    length = mp.sqrt(px * px + py * py + rise * rise)
    cosang = (na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]) / (mp.norm(na) * mp.norm(nb))
    return [plan, length, mp.tan(mp.asin(rise / length)), mp.acos(px / plan), mp.acos(cosang)]


def roof_area(plan: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route O: plan sqrt(1 + p^2)."""
    return plan * mp.sqrt(1 + p * p)


@high
def roof_area_s(plan: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S: plan times the norm of the cross product of (1, 0, 0) and (0, 1, p)."""
    c = mp.matrix([0, -p, 1])
    return plan * mp.norm(c)


def gable(span: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route O: span^2 p / 4."""
    return span * span * p / 4


def gable_s(span: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S: mpmath.quad of the height of the gable over the span."""
    half = span / 2
    return mp.quad(lambda x: p * (half - abs(x - half)), [0, half, span])


# ---- sun shading ---------------------------------------------------------------------------


def wrap(d: mp.mpf) -> mp.mpf:
    """Return d reduced to (-pi, pi] (exact pi)."""
    tau = 2 * mp.pi
    d = d - tau * mp.floor(d / tau)
    return d - tau if d > mp.pi else d


def shadow_angles(alt: mp.mpf, az: mp.mpf, waz: mp.mpf) -> list:
    """Route O: [horizontal, vertical, facing]."""
    g = wrap(az - waz)
    v = mp.atan2(mp.sin(alt), mp.cos(alt) * mp.cos(g))
    return [g, v, mp.mpf(1 if alt > 0 and mp.cos(g) > 0 else 0)]


@high
def shadow_angles_s(alt: mp.mpf, az: mp.mpf, waz: mp.mpf) -> list:
    """Route S: the sun vector and the wall normal in east-north-up coordinates."""
    s = [mp.cos(alt) * mp.sin(az), mp.cos(alt) * mp.cos(az), mp.sin(alt)]
    n = [mp.sin(waz), mp.cos(waz), mp.mpf(0)]
    u = [mp.cos(waz), -mp.sin(waz), mp.mpf(0)]
    sn = s[0] * n[0] + s[1] * n[1]
    su = s[0] * u[0] + s[1] * u[1]
    g = mp.atan2(su, sn)
    v = mp.atan2(s[2], sn)
    return [g, v, mp.mpf(1 if s[2] > 0 and sn > 0 else 0)]


def clamp01(v: mp.mpf) -> mp.mpf:
    """Return v limited to [0, 1]."""
    return max(mp.mpf(0), min(mp.mpf(1), v))


def overhang(p: mp.mpf, gap: mp.mpf, h: mp.mpf, va: mp.mpf) -> mp.mpf:
    """Route O: clamp((p tan(va) - gap) / h, 0, 1)."""
    return clamp01((p * mp.tan(va) - gap) / h)


@high
def overhang_s(p: mp.mpf, gap: mp.mpf, h: mp.mpf, va: mp.mpf) -> mp.mpf:
    """Route S: the sun ray (cos va, sin va) in the plane of the profile from the overhang edge."""
    drop = p * mp.sin(va) / mp.cos(va)
    shaded = min(max(drop - gap, mp.mpf(0)), h)
    return shaded / h


def overhang_projection(gap: mp.mpf, h: mp.mpf, va: mp.mpf, frac: mp.mpf) -> mp.mpf:
    """Route O: (gap + frac h) / tan(va)."""
    return (gap + frac * h) / mp.tan(va)


@high
def overhang_projection_s(gap: mp.mpf, h: mp.mpf, va: mp.mpf, frac: mp.mpf) -> mp.mpf:
    """Route S: the root in p of p tan(va) - gap - frac h (mpmath.findroot)."""
    t = mp.sin(va) / mp.cos(va)
    target = gap + frac * h
    if target == 0:
        return mp.mpf(0)
    return mp.findroot(lambda p: p * t - target, target / t * mp.mpf("1.5"))


def fin(p: mp.mpf, gap: mp.mpf, w: mp.mpf, ha: mp.mpf) -> mp.mpf:
    """Route O: clamp((p |tan(ha)| - gap) / w, 0, 1)."""
    return clamp01((p * abs(mp.tan(ha)) - gap) / w)


@high
def fin_s(p: mp.mpf, gap: mp.mpf, w: mp.mpf, ha: mp.mpf) -> mp.mpf:
    """Route S: the horizontal sun ray (sin ha, cos ha) from the fin edge."""
    reach = p * abs(mp.sin(ha)) / mp.cos(ha)
    return min(max(reach - gap, mp.mpf(0)), w) / w


# ---- circular arcs -------------------------------------------------------------------------


def arc_parts(r: mp.mpf, ang: mp.mpf, c: mp.mpf, h: mp.mpf) -> list:
    """Return [radius, angle, chord, rise, arc_length, area] (area at 2 DPS digits)."""
    with mp.workdps(2 * DPS):
        area = r * r * (ang - mp.sin(ang)) / 2
    return [r, ang, c, h, r * ang, +area]


def arc_chord_rise(c: mp.mpf, h: mp.mpf) -> list:
    """Route O: R = ((c/2)^2 + h^2) / (2 h), angle = 2 atan2(c/2, R - h)."""
    a = c / 2
    r = (a * a + h * h) / (2 * h)
    return arc_parts(r, 2 * mp.atan2(a, r - h), c, h)


def arc_segment_s(r: mp.mpf, c: mp.mpf, h: mp.mpf) -> list:
    """Return route S: the angle by acos, the arc and the area by mpmath.quad."""
    a = c / 2
    with mp.workdps(2 * DPS):
        ang = 2 * mp.acos((r - h) / r) if h <= r else 2 * mp.pi - 2 * mp.acos((h - r) / r)
        if h <= r:
            area = mp.quad(lambda x: mp.sqrt(r * r - x * x) - (r - h), [-a, 0, a])
        else:
            disc = mp.pi * r * r
            area = disc - mp.quad(lambda x: (2 * r - h) - (r - mp.sqrt(r * r - x * x)),
                                  [-a, 0, a])
        arc = mp.quad(lambda _t: r, [0, ang])
    return [r, +ang, c, h, +arc, +area]


def arc_chord_rise_s(c: mp.mpf, h: mp.mpf) -> list:
    """Route S of arc_from_chord_rise: the radius from the intersecting chords rule."""
    a = c / 2
    r = h / 2 + a * a / (2 * h)
    return arc_segment_s(r, c, h)


def arc_radius_angle(r: mp.mpf, ang: mp.mpf) -> list:
    """Route O: chord 2 R sin(angle / 2), rise R (1 - cos(angle / 2)) at 2 DPS digits."""
    with mp.workdps(2 * DPS):
        c = 2 * r * mp.sin(ang / 2)
        h = r * (1 - mp.cos(ang / 2))
    return arc_parts(r, ang, +c, +h)


def arc_radius_angle_s(r: mp.mpf, ang: mp.mpf) -> list:
    """Route S of arc_from_radius_angle: chord and rise from the end point of the arc."""
    with mp.workdps(2 * DPS):
        x, y = r * mp.cos(ang / 2), r * mp.sin(ang / 2)
        c = 2 * y
        h = r - x
    return arc_segment_s(r, +c, +h)
