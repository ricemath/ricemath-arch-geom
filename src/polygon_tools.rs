//! Shared checks for polygon construction. Length units are caller-selected.
//! Determinants are evaluated in T without a fitted tolerance. Exact touches and overlaps
//! of nonadjacent edges are rejected. Consecutive collinear vertices are rejected too;
//! callers must remove them and any repeated closing vertex. Source: elementary segment
//! determinants, read: none, locator: missing.
use crate::error::{check_finite, finite, invalid};
use crate::{Error, Float};
use core::fmt;

/// Polygon construction failure; lengths are counts of buffer elements (unitless).
/// Same variants for f32/f64. Citation: derived geometry, no source read.
/// Range: finite simple rings and buffer element counts. Example: a zero-length output
/// for a valid triangle gives `BufferTooSmall { name: "output", needed: 1 }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolygonToolsError {
    /// Input or arithmetic failure, with the existing core error semantics.
    Geometry(Error),
    /// A caller buffer needs more elements. No allocation is performed.
    BufferTooSmall {
        /// Argument whose capacity is insufficient.
        name: &'static str,
        /// Required number of elements, not bytes.
        needed: usize,
    },
    /// The cut has more than one positive-area component; one ring cannot represent it.
    Disconnected,
}
impl From<Error> for PolygonToolsError {
    fn from(error: Error) -> Self {
        Self::Geometry(error)
    }
}
impl fmt::Display for PolygonToolsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(e) => e.fmt(f),
            Self::BufferTooSmall { name, needed } => write!(f, "{name} needs {needed} elements"),
            Self::Disconnected => f.write_str("the cut has multiple components"),
        }
    }
}
impl core::error::Error for PolygonToolsError {}

pub(crate) fn capacity(
    name: &'static str,
    actual: usize,
    needed: usize,
) -> Result<(), PolygonToolsError> {
    if actual < needed {
        Err(PolygonToolsError::BufferTooSmall { name, needed })
    } else {
        Ok(())
    }
}
pub(crate) fn point<T: Float>(v: &[[T; 2]], i: usize) -> Result<[T; 2], Error> {
    v.get(i)
        .copied()
        .ok_or_else(|| invalid("vertices", "missing vertex"))
}
pub(crate) fn cross<T: Float>(
    [ax, ay]: [T; 2],
    [bx, by]: [T; 2],
    [cx, cy]: [T; 2],
) -> Result<T, Error> {
    finite(finite((bx - ax) * (cy - ay))? - finite((by - ay) * (cx - ax))?)
}
fn between<T: Float>([ax, ay]: [T; 2], [bx, by]: [T; 2], [px, py]: [T; 2]) -> bool {
    (px - ax) * (px - bx) <= T::ZERO && (py - ay) * (py - by) <= T::ZERO
}
fn intersects<T: Float>(a: [T; 2], b: [T; 2], c: [T; 2], d: [T; 2]) -> Result<bool, Error> {
    let (p, q, r, s) = (
        cross(a, b, c)?,
        cross(a, b, d)?,
        cross(c, d, a)?,
        cross(c, d, b)?,
    );
    Ok((p == T::ZERO && between(a, b, c))
        || (q == T::ZERO && between(a, b, d))
        || (r == T::ZERO && between(c, d, a))
        || (s == T::ZERO && between(c, d, b))
        || ((p > T::ZERO) != (q > T::ZERO)
            && p != T::ZERO
            && q != T::ZERO
            && (r > T::ZERO) != (s > T::ZERO)
            && r != T::ZERO
            && s != T::ZERO))
}
pub(crate) fn validate<T: Float>(v: &[[T; 2]], name: &'static str) -> Result<T, Error> {
    if v.len() < 3 {
        return Err(invalid(name, "needs at least three vertices"));
    }
    for &[x, y] in v {
        check_finite(name, x)?;
        check_finite(name, y)?;
    }
    let origin = point(v, 0)?;
    let mut area = T::ZERO;
    for (i, (&a, &b)) in v.iter().zip(v.iter().cycle().skip(1)).enumerate() {
        let c = point(v, (i + 2) % v.len())?;
        if cross(a, b, c)? == T::ZERO {
            return Err(invalid(name, "repeated or collinear vertices"));
        }
        area = finite(area + cross(origin, a, b)?)?;
        for (j, (&c, &d)) in v
            .iter()
            .zip(v.iter().cycle().skip(1))
            .enumerate()
            .skip(i + 1)
        {
            if j == i + 1 || (i == 0 && j + 1 == v.len()) {
                continue;
            }
            if intersects(a, b, c, d)? {
                return Err(invalid(name, "edges cross or touch"));
            }
        }
    }
    if area == T::ZERO {
        return Err(invalid(name, "has zero area"));
    }
    Ok(if area > T::ZERO { T::ONE } else { -T::ONE })
}
