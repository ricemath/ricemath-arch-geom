//! Ear clipping derived from segment determinants (read: none, locator: missing).
//! A convex corner has orientation * cross(a,b,c) > 0. It is an ear when no other
//! active vertex lies in or on its triangle: all three oriented determinants >= 0
//! is the containment test. Removing one ear leaves a simple polygon; n-3 removals
//! leave the final triangle, so exactly n-2 triangles are returned. Coordinates use
//! caller length units; triangle areas use squared units. Work is O(n^3), space O(n).
use crate::error::invalid;
use crate::polygon_tools::{capacity, cross, point, validate};
use crate::{Float, PolygonToolsError};

/// Triangulate a simple polygon into triples of original vertex indices.
/// Citation: derived ear clipping, read: none, locator: missing.
/// # Usage
/// `output` holds n-2 triples; `scratch` holds n indices. Returns the written triangle count.
/// Coordinates must be finite in one length unit. Either orientation is accepted.
/// No closing duplicate, collinear consecutive vertices, edge crossings or touches.
/// No source text read; derivation is in the module doc. Evaluates in f32 or f64.
/// # Examples
/// ```
/// use ricemath_arch_geom::polygon_triangulate;
/// let v = [[0.0_f64,0.0], [2.0,0.0], [0.0,2.0]];
/// let mut triangles = [[0;3];1];
/// assert_eq!(polygon_triangulate(&v, &mut triangles, &mut [0;3]), Ok(1));
/// ```
/// # Errors
/// Geometry errors reject invalid rings or nonfinite determinants. Buffer errors give exact
/// needed lengths and write nothing. On arithmetic failure scratch/output may be partly written.
/// # How it fits
///
/// Call [`polygon_props`](crate::polygon_props) before it to check the ring. Call [`polygon_clip_half_plane`](crate::polygon_clip_half_plane) before it to trim the ring first.
///
/// # See also
/// [`crate::polygon_props`], [`crate::polygon_clip_half_plane`].
/// # References
///
/// Method: `docs/methods/polygon_triangulate.md#polygon_triangulate`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn polygon_triangulate<T: Float>(
    vertices: &[[T; 2]],
    output: &mut [[usize; 3]],
    scratch: &mut [usize],
) -> Result<usize, PolygonToolsError> {
    let sign = validate(vertices, "vertices")?;
    let n = vertices.len();
    capacity("output", output.len(), n - 2)?;
    capacity("scratch", scratch.len(), n)?;
    for (slot, i) in scratch.iter_mut().zip(0..n) {
        *slot = i;
    }
    let mut count = n;
    let mut written = 0;
    while count > 3 {
        let mut found = false;
        let candidates = count;
        for i in 0..candidates {
            let indices = [
                active(scratch, (i + count - 1) % count)?,
                active(scratch, i)?,
                active(scratch, (i + 1) % count)?,
            ];
            if !ear(vertices, scratch, count, indices, sign)? {
                continue;
            }
            if let Some(slot) = output.get_mut(written) {
                *slot = indices;
            }
            written += 1;
            for j in i..count - 1 {
                let next = active(scratch, j + 1)?;
                if let Some(slot) = scratch.get_mut(j) {
                    *slot = next;
                }
            }
            count -= 1;
            found = true;
            break;
        }
        if !found {
            return Err(invalid("vertices", "no ear in working precision").into());
        }
    }
    if let Some(slot) = output.get_mut(written) {
        *slot = [
            active(scratch, 0)?,
            active(scratch, 1)?,
            active(scratch, 2)?,
        ];
    }
    Ok(written + 1)
}
fn active(v: &[usize], i: usize) -> Result<usize, PolygonToolsError> {
    v.get(i)
        .copied()
        .ok_or_else(|| invalid("scratch", "missing index").into())
}
fn ear<T: Float>(
    v: &[[T; 2]],
    scratch: &[usize],
    count: usize,
    [a, b, c]: [usize; 3],
    sign: T,
) -> Result<bool, PolygonToolsError> {
    let (pa, pb, pc) = (point(v, a)?, point(v, b)?, point(v, c)?);
    if sign * cross(pa, pb, pc)? <= T::ZERO {
        return Ok(false);
    }
    for &i in scratch.iter().take(count) {
        if i == a || i == b || i == c {
            continue;
        }
        let p = point(v, i)?;
        if sign * cross(pa, pb, p)? >= T::ZERO
            && sign * cross(pb, pc, p)? >= T::ZERO
            && sign * cross(pc, pa, p)? >= T::ZERO
        {
            return Ok(false);
        }
    }
    Ok(true)
}
