//! Mitred polygon offset (read: none, locator: missing).
//! Let u1 and u2 be the unit edge directions at a vertex p and n1, n2 their outward unit
//! normals (outward = right of a counterclockwise ring). Shifting both edge lines by the signed
//! distance d meets at p + d(n1+n2)/(1+n1.n2), the mitre tip. Its distance from p is d times
//! sqrt(2/(1+n1.n2)); that factor is the mitre ratio. Where the shifted lines diverge (d times
//! the turn of the corner is positive) the corner is a gap: a ratio above the limit cuts it
//! with a bevel p+d n1, p+d n2. Elsewhere the shifted lines cross and the tip is always used.
//! The result is accepted only if every edge keeps its direction, the ring is simple, keeps
//! the orientation, and is inside (inward) or around (outward) the input ring.
//! No tolerance or fitted constant is used; predicates are in the caller's float type.
use crate::error::{check_finite, finite, invalid};
use crate::polygon_tools::{capacity, cross, point, validate};
use crate::{Error, Float, PolygonToolsError};
use core::fmt;

/// Polygon offset failure; counts are buffer elements (unitless). Same variants for f32/f64.
/// Citation: derived geometry, no source read.
/// Range: finite simple rings. Example: a 4 by 4 square offset inward by 2 gives `Vanished`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolygonOffsetError {
    /// Input or arithmetic failure, with the existing core error semantics.
    Geometry(Error),
    /// The output buffer needs more elements. Nothing is written.
    BufferTooSmall {
        /// Required number of vertices, not bytes.
        needed: usize,
    },
    /// An edge of the offset ring reverses or shrinks to a point: the polygon vanished.
    /// No ring is given.
    Vanished,
    /// The offset ring crosses or touches itself or is not around/inside the input. This
    /// includes a split into several polygons: no list of polygons is given, only this error.
    SelfIntersecting,
}
impl From<Error> for PolygonOffsetError {
    fn from(error: Error) -> Self {
        Self::Geometry(error)
    }
}
impl From<PolygonToolsError> for PolygonOffsetError {
    fn from(error: PolygonToolsError) -> Self {
        match error {
            PolygonToolsError::Geometry(e) => Self::Geometry(e),
            PolygonToolsError::BufferTooSmall { needed, .. } => Self::BufferTooSmall { needed },
            _ => Self::SelfIntersecting,
        }
    }
}
impl fmt::Display for PolygonOffsetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(e) => e.fmt(f),
            Self::BufferTooSmall { needed } => write!(f, "output needs {needed} vertices"),
            Self::Vanished => f.write_str("the offset polygon vanished"),
            Self::SelfIntersecting => f.write_str("the offset polygon crosses itself or splits"),
        }
    }
}
impl core::error::Error for PolygonOffsetError {}

type Corner<T> = ([T; 2], Option<[T; 2]>);

fn unit<T: Float>(a: [T; 2], b: [T; 2], sign: T) -> Result<[T; 2], Error> {
    let (dx, dy) = (finite(b[0] - a[0])?, finite(b[1] - a[1])?);
    let len = finite(dx.hypot(dy))?;
    Ok([finite(sign * dy / len)?, finite(-sign * dx / len)?])
}

/// The one or two output points of vertex `i`: a mitre tip or a bevel pair.
///
/// Unit: the coordinate unit of the input (metres); `d` is a distance in that unit.
/// Range: finite coordinates, positive miter limit.
/// Example: see the offset tests of a square and an L shape.
/// Citation: none, an internal helper.
/// Evaluated in the caller's type, f32 or f64.
fn corner<T: Float>(
    v: &[[T; 2]],
    i: usize,
    (sign, d, limit): (T, T, T),
) -> Result<Corner<T>, Error> {
    let n = v.len();
    let (a, p, b) = (
        point(v, (i + n - 1) % n)?,
        point(v, i)?,
        point(v, (i + 1) % n)?,
    );
    let (n1, n2) = (unit(a, p, sign)?, unit(p, b, sign)?);
    let c = finite(n1[0] * n2[0] + n1[1] * n2[1])?;
    let gap = d * sign * cross(a, p, b)? > T::ZERO;
    let one_plus = T::ONE + c;
    if gap && T::from_u32(2) > limit * limit * one_plus {
        let first = [finite(p[0] + d * n1[0])?, finite(p[1] + d * n1[1])?];
        let second = [finite(p[0] + d * n2[0])?, finite(p[1] + d * n2[1])?];
        return Ok((first, Some(second)));
    }
    let k = finite(d / one_plus)?;
    Ok((
        [
            finite(p[0] + k * (n1[0] + n2[0]))?,
            finite(p[1] + k * (n1[1] + n2[1]))?,
        ],
        None,
    ))
}

fn inside<T: Float>(ring: &[[T; 2]], p: [T; 2]) -> Result<bool, Error> {
    let mut inner = false;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        if (a[1] > p[1]) != (b[1] > p[1]) && (cross(a, b, p)? > T::ZERO) == (b[1] > a[1]) {
            inner = !inner;
        }
    }
    Ok(inner)
}

/// Offset a simple polygon by a signed distance with mitred corners and a miter limit.
/// Evaluated in f32 or f64, without widening f32 arithmetic.
/// # Usage
/// Coordinates and `distance` share one length unit. A positive distance grows the polygon
/// (outward), a negative one shrinks it (inward); zero copies it. `miter_limit` is a
/// dimensionless number of at least 1: at a corner where the offset lines diverge (convex
/// corners outward, reflex corners inward) the mitre tip is kept when its distance from the
/// vertex is at most `miter_limit` times `abs(distance)`; otherwise the corner is cut by a
/// bevel and gives two vertices. A limit of 1 bevels every such corner. Where the offset lines
/// cross, the tip is always used. Input rules are those of [`crate::polygon_clip_half_plane`]:
/// at least three finite vertices, no collinear neighbours, no closing duplicate, no crossing
/// or touching edges, either orientation (kept). The output needs `n` to `2n` vertices;
/// the count is returned.
/// Citation: module derivation, no source read.
/// # Examples
/// ```
/// use ricemath_arch_geom::polygon_offset;
/// let v = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
/// let mut out = [[0.0; 2]; 8];
/// assert_eq!(polygon_offset(&v, -1.0, 2.0, &mut out), Ok(4));
/// assert_eq!(out[0], [1.0, 1.0]);
/// ```
/// # Errors
/// `Geometry` for invalid input (also a limit below 1) or nonfinite arithmetic;
/// `BufferTooSmall` with the needed count (nothing written); `Vanished` when an edge of the
/// offset reverses or shrinks to a point; `SelfIntersecting` when the offset ring crosses or
/// touches itself (this includes an inward split into several polygons, which is not
/// returned as a list) or is not inside (inward) or around (outward) the input. Other errors
/// may leave partial output. Only the returned prefix is a result.
/// # How it fits
///
/// Call [`polygon_props`](crate::polygon_props) before it to check the ring and after it to measure the new ring. Use [`polygon_clip_convex`](crate::polygon_clip_convex) instead to cut a ring to a convex shape.
///
/// # See also
/// [`polygon_clip_convex`](crate::polygon_clip_convex), [`crate::polygon_props`].
/// # References
///
/// Method: `docs/methods/polygon_offset.md#polygon_offset`.
///
/// - No source text was read; the method is derived here.
pub fn polygon_offset<T: Float>(
    vertices: &[[T; 2]],
    distance: T,
    miter_limit: T,
    output: &mut [[T; 2]],
) -> Result<usize, PolygonOffsetError> {
    let sign = validate(vertices, "vertices")?;
    check_finite("distance", distance)?;
    check_finite("miter_limit", miter_limit)?;
    if miter_limit < T::ONE {
        return Err(invalid("miter_limit", "must be at least 1").into());
    }
    let n = vertices.len();
    let param = (sign, distance, miter_limit);
    let mut count = 0;
    for i in 0..n {
        count += 1 + usize::from(corner(vertices, i, param)?.1.is_some());
    }
    capacity("output", output.len(), count)?;
    let mut slots = output.iter_mut();
    for i in 0..n {
        let (first, second) = corner(vertices, i, param)?;
        for p in core::iter::once(first).chain(second) {
            if let Some(slot) = slots.next() {
                *slot = p;
            }
        }
    }
    if distance == T::ZERO {
        return Ok(count);
    }
    for i in 0..n {
        let (first, second) = corner(vertices, i, param)?;
        let start = second.unwrap_or(first);
        let (next, _) = corner(vertices, (i + 1) % n, param)?;
        let (a, b) = (point(vertices, i)?, point(vertices, (i + 1) % n)?);
        let along = (next[0] - start[0]) * (b[0] - a[0]) + (next[1] - start[1]) * (b[1] - a[1]);
        if finite(along)? <= T::ZERO {
            return Err(PolygonOffsetError::Vanished);
        }
    }
    let ring = output
        .get(..count)
        .ok_or_else(|| invalid("output", "missing output"))?;
    match validate(ring, "output") {
        Ok(s) if s == sign => {}
        Err(Error::NotFinite) => return Err(Error::NotFinite.into()),
        _ => return Err(PolygonOffsetError::SelfIntersecting),
    }
    let mut placed = true;
    if distance < T::ZERO {
        for &p in ring {
            placed &= inside(vertices, p)?;
        }
    } else {
        for &p in vertices {
            placed &= inside(ring, p)?;
        }
    }
    if placed {
        Ok(count)
    } else {
        Err(PolygonOffsetError::SelfIntersecting)
    }
}

#[rustfmt::skip]
#[path = "generated/polygon_offset.rs"]
mod forms;
pub use forms::*;
