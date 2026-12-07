//! Area, signed area, perimeter and centroid of a simple polygon, and the volume under a
//! sloped plane over that polygon.
//!
//! The vertices go once around the outline. A self-crossing is not checked. Either direction
//! is accepted: [`PolygonProps::signed_area`] is positive counterclockwise and negative
//! clockwise, and the area, the perimeter, the centroid and the volume do not depend on the
//! direction. A last vertex equal to the first is allowed (that edge has length 0).
//!
//! The shoelace sums are taken about the first vertex, so a polygon far from the origin keeps
//! its accuracy. Operation order (the fixtures were measured with it), with `o` the first
//! vertex and `s2 = sx = sy = 0` at the start, for each edge from `p` to the next vertex `q`:
//! `ax = p.x - o.x`, `ay = p.y - o.y`, `bx = q.x - o.x`, `by = q.y - o.y`,
//! `c = ax * by - bx * ay`, `s2 = s2 + c`, `sx = sx + (ax + bx) * c`,
//! `sy = sy + (ay + by) * c`, and the perimeter adds `(q.x - p.x).hypot(q.y - p.y)`.
//! Then `signed_area = s2 * 1/2`, `area` is its absolute value, `t = 3 * s2`,
//! `cx = o.x + sx / t` and `cy = o.y + sy / t`.
//!
//! The plane is `z = z0 + gx * x + gy * y`. The volume is the absolute area times the plane's
//! height at the centroid, in this order:
//! `((z0 + gx * o.x) + gy * o.y) + (gx * (sx / t) + gy * (sy / t))`.
//! A result that is not finite (including a sum that overflows the type) is [`Error::NotFinite`].

use core::ops::Add;

use crate::error::{Error, check_finite, finite, invalid};
use crate::float::Float;

/// Area, signed area, perimeter and centroid of one simple polygon.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolygonProps<T> {
    /// Absolute area. It does not depend on the direction of the vertices.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub area: T,
    /// Signed area: positive counterclockwise, negative clockwise.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub signed_area: T,
    /// Sum of the edge lengths.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub perimeter: T,
    /// The x coordinate of the centroid.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub cx: T,
    /// The y coordinate of the centroid.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub cy: T,
}

/// Shoelace sums about [`Sums::origin`]. `cross` is `s2`; the moments are `sx` and `sy`.
struct Sums<T> {
    cross: T,
    moment_x: T,
    moment_y: T,
    perimeter: T,
    origin: [T; 2],
}

/// True for +0 and -0, and false for NaN, the same split as `value == 0`.
///
/// `Float` has `PartialOrd` and not `PartialEq`, so this cannot be `==`.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn is_zero<T: Float>(value: T) -> bool {
    let not_positive = value <= T::ZERO;
    not_positive && value >= T::ZERO
}

/// Shoelace sums about the first vertex, or the input error of the vertices.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn shoelace<T: Float>(vertices: &[[T; 2]], name: &'static str) -> Result<Sums<T>, Error> {
    if vertices.len() < 3 {
        return Err(invalid(name, "needs at least 3 vertices"));
    }
    for vertex in vertices {
        let [x, y] = *vertex;
        check_finite(name, x)?;
        check_finite(name, y)?;
    }
    let Some(origin) = vertices.first().copied() else {
        return Err(invalid(name, "needs at least 3 vertices"));
    };
    let [ox, oy] = origin;
    let mut cross = T::ZERO;
    let mut moment_x = T::ZERO;
    let mut moment_y = T::ZERO;
    let mut perimeter = T::ZERO;
    // The edge after the last vertex is the first vertex. Sums stay about `origin`.
    for (start, end) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        let [px, py] = *start;
        let [qx, qy] = *end;
        let ax = px - ox;
        let ay = py - oy;
        let bx = qx - ox;
        let by = qy - oy;
        let c = ax * by - bx * ay;
        // `Float` implements `Add` and not `AddAssign`, so `+=` does not compile.
        cross = Add::add(cross, c);
        moment_x = Add::add(moment_x, (ax + bx) * c);
        moment_y = Add::add(moment_y, (ay + by) * c);
        perimeter = Add::add(perimeter, (qx - px).hypot(qy - py));
    }
    if is_zero(cross) {
        return Err(invalid(name, "has zero area"));
    }
    Ok(Sums {
        cross,
        moment_x,
        moment_y,
        perimeter,
        origin,
    })
}

/// Area, signed area, perimeter and centroid of a simple polygon.
///
/// The shoelace sums run about the first vertex. For each edge `(p, q)`,
/// `c = (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y)`,
/// `s2 = s2 + c`, `sx = sx + (ax + bx) * c`, `sy = sy + (ay + by) * c`, and the perimeter
/// adds `(q.x - p.x).hypot(q.y - p.y)`. Then `signed_area = s2 * 1/2`, `area` is its
/// absolute value, `t = 3 * s2`, `cx = o.x + sx / t` and `cy = o.y + sy / t`.
///
/// At least 3 finite vertices and a nonzero area. A last vertex equal to the first is
/// allowed. A self-crossing is not checked. `signed_area` is positive counterclockwise and
/// negative clockwise; the other fields do not depend on the direction.
///
/// # Usage
///
/// Use this for the area, perimeter and centroid of a plan outline. Use
/// [`polygon_volume_under_plane`] when the polygon is a
/// footprint under a sloped surface. `vertices` is a list of `[x, y]` in one unit: at least
/// 3, finite, a simple outline with a nonzero area. Give it in either direction; the first
/// vertex may repeat at the end. Common mistake: a self-crossing outline is not detected
/// and gives a wrong area.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"vertices"` when there are fewer than 3 vertices (`"needs at
/// least 3 vertices"`), a coordinate is not finite (`"must be finite"`), or the area is zero
/// (`"has zero area"`). [`Error::NotFinite`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::polygon_props;
/// // Base 4 and height 3: the area is 6.
/// let p = polygon_props(&[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]]).unwrap();
/// assert!((p.area - 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`polygon_volume_under_plane`]: volume under a plane over the polygon.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn polygon_props<T: Float>(vertices: &[[T; 2]]) -> Result<PolygonProps<T>, Error> {
    let sums = shoelace(vertices, "vertices")?;
    let signed_area = sums.cross * T::HALF;
    let area = signed_area.abs();
    let divisor = T::from_u32(3) * sums.cross;
    let [ox, oy] = sums.origin;
    let cx = ox + sums.moment_x / divisor;
    let cy = oy + sums.moment_y / divisor;
    Ok(PolygonProps {
        area: finite(area)?,
        signed_area: finite(signed_area)?,
        perimeter: finite(sums.perimeter)?,
        cx: finite(cx)?,
        cy: finite(cy)?,
    })
}

/// Volume under the plane `z = z0 + gx * x + gy * y` over a simple polygon.
///
/// The volume is `area * z(cx, cy)`, with the area and the centroid from [`polygon_props`].
/// With the shoelace sums `s2`, `sx` and `sy` about the first vertex `o` and `t = 3 * s2`,
/// the height is `((z0 + gx * o.x) + gy * o.y) + (gx * (sx / t) + gy * (sy / t))`. The area
/// is the absolute value of `s2 * 1/2`, so a clockwise outline gives the same volume. The
/// volume is negative where the plane is below 0.
///
/// The vertex rules are the rules of [`polygon_props`]. `z0`, `gx` and `gy` are finite, and
/// they are checked after the vertices (a bad outline is reported before a bad coefficient).
///
/// # Usage
///
/// Use this for the volume between a plan outline and a plane `z = z0 + gx * x + gy * y`,
/// for example a cut or fill under a sloped surface. Use
/// [`polygon_props`] for the plan area only. `vertices` follow the
/// rules of [`polygon_props`]. `z0` is a height; `gx` and `gy` are
/// slopes (height per unit of length), all finite. Common mistake: the volume is negative
/// where the plane is below 0; it is not an absolute value.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"vertices"` for the same causes as [`polygon_props`].
/// `"z0"`, `"gx"` or `"gy"` when that coefficient is not finite (`"must be finite"`).
/// [`Error::NotFinite`] when the volume is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::polygon_volume_under_plane;
/// // Area 6 under a flat height of 2: the volume is 12.
/// let v = polygon_volume_under_plane(
///     &[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]],
///     2.0,
///     0.0,
///     0.0,
/// )
/// .unwrap();
/// assert!((v - 12.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`polygon_props`]: area and centroid of the outline.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn polygon_volume_under_plane<T: Float>(
    vertices: &[[T; 2]],
    z0: T,
    gx: T,
    gy: T,
) -> Result<T, Error> {
    let sums = shoelace(vertices, "vertices")?;
    check_finite("z0", z0)?;
    check_finite("gx", gx)?;
    check_finite("gy", gy)?;
    let area = (sums.cross * T::HALF).abs();
    let divisor = T::from_u32(3) * sums.cross;
    let [ox, oy] = sums.origin;
    let zc = ((z0 + gx * ox) + gy * oy)
        + (gx * (sums.moment_x / divisor) + gy * (sums.moment_y / divisor));
    finite(area * zc)
}

/// Net area, total boundary perimeter and centroid of a polygon with holes.
/// Each ring uses the local shoelace operation order of [`polygon_props`]. For ring i,
/// `A_i = abs(s2_i * 1/2)`, `t_i = 3 * s2_i`, and its offset from the outer first
/// vertex o is `d_i = (first_i - o) + (sx_i / t_i, sy_i / t_i)`.
/// Initialize `A = A_outer`, `M = A_outer * d_outer`, and the outer perimeter.
/// In hole order, subtract `A_i` from A, subtract `A_i * d_i` from each component
/// of M, and add the ring perimeter. The centroid is `o + M / A`.
/// The signed area is A with the sign of the outer shoelace sum.
/// # Usage
/// Use for outlines with openings. Rings follow [`polygon_props`] rules in either direction.
/// A repeated closing vertex is allowed. Hole orientation never changes subtraction.
/// Containment, intersections and self-crossings are not checked; supply disjoint holes.
/// # Errors
/// [`Error::InvalidInput`] names `"outer"` or `"holes"` when that ring has fewer
/// than three vertices, a nonfinite coordinate or zero area. It names `"holes"`
/// when the net area is nonpositive. [`Error::NotFinite`] reports overflow of
/// intermediate sums or results.
/// # Examples
/// ```
/// use ricemath_arch_geom::polygon::polygon_with_holes_props;
/// let outer = [[0.0_f64, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
/// let hole = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
/// let p = polygon_with_holes_props(&outer, &[&hole]).unwrap();
/// assert!((p.area - 60.0).abs() < 1e-12);
/// ```
/// # See also
/// - [`polygon_props`]: properties of one ring.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn polygon_with_holes_props<T: Float>(
    outer: &[[T; 2]],
    holes: &[&[[T; 2]]],
) -> Result<PolygonProps<T>, Error> {
    let sums = shoelace(outer, "outer")?;
    let [ox, oy] = sums.origin;
    let mut area = finite(sums.cross * T::HALF)?.abs();
    let divisor = finite(T::from_u32(3) * sums.cross)?;
    let mut mx = finite(area * (finite(sums.moment_x)? / divisor))?;
    let mut my = finite(area * (finite(sums.moment_y)? / divisor))?;
    let mut perimeter = finite(sums.perimeter)?;
    for hole in holes {
        let ring = shoelace(hole, "holes")?;
        let a = finite(ring.cross * T::HALF)?.abs();
        let t = finite(T::from_u32(3) * ring.cross)?;
        let [hx, hy] = ring.origin;
        let dx = finite((hx - ox) + finite(ring.moment_x)? / t)?;
        let dy = finite((hy - oy) + finite(ring.moment_y)? / t)?;
        area = finite(area - a)?;
        mx = finite(mx - finite(a * dx)?)?;
        my = finite(my - finite(a * dy)?)?;
        perimeter = finite(perimeter + finite(ring.perimeter)?)?;
    }
    if area <= T::ZERO {
        return Err(invalid("holes", "net area must be greater than 0"));
    }
    Ok(PolygonProps {
        area,
        signed_area: if sums.cross < T::ZERO { -area } else { area },
        perimeter,
        cx: finite(ox + mx / area)?,
        cy: finite(oy + my / area)?,
    })
}
