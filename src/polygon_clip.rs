//! Polygon clipping from affine signed distances (read: none, locator: missing).
//! For directed line a->b, d(p)=cross(a,b,p). The retained half-plane has d>=0.
//! Along edge p+t(q-p), d=d(p)+t(d(q)-d(p)); hence t=d(p)/(d(p)-d(q)).
//! Emit retained vertices and strict sign-change intersections in boundary order.
//! Zero-area contacts return an empty ring. Boundaries belong to both half-planes.
//! A single ring cannot encode disconnected cuts; these return Disconnected.
//! No tolerance or fitted constant is used; predicates are in the caller's float type.
use crate::error::{check_finite, finite, invalid};
use crate::polygon_tools::{capacity, cross, validate};
use crate::{Float, PolygonToolsError};

/// Clip a simple polygon to the left of a directed line, returning the vertex count.
/// Evaluated in f32 or f64, without widening f32 arithmetic.
/// # Usage
/// All coordinates are finite lengths in one unit. `line_start != line_end`.
/// Input must have at least three vertices, no collinear consecutive vertices, no closing
/// duplicate and no crossing or touching edges. Output keeps the input orientation.
/// Boundary-only contacts return zero. Citation: module derivation, no source read.
/// # Examples
/// ```
/// use ricemath_arch_geom::polygon_clip_half_plane;
/// let v = [[0.0_f64,0.0],[2.0,0.0],[0.0,2.0]];
/// assert_eq!(polygon_clip_half_plane(&v,[3.0,0.0],[3.0,1.0],&mut [[0.0;2];4]),Ok(3));
/// ```
/// # Errors
/// Geometry errors reject invalid inputs or nonfinite arithmetic. Buffer errors give the
/// exact needed vertex count and write nothing. A disconnected cut returns `Disconnected`;
/// other errors may leave partial output. Only the returned prefix is a result.
/// # How it fits
///
/// Call [`polygon_clip_convex`] instead to clip against a convex ring. Call [`polygon_triangulate`](crate::polygon_triangulate()) after it to split the result into triangles.
///
/// # See also
/// [`polygon_clip_convex`], [`crate::polygon_triangulate()`].
/// # References
///
/// Method: `docs/methods/polygon_clip.md#polygon_clip_half_plane`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn polygon_clip_half_plane<T: Float>(
    vertices: &[[T; 2]],
    line_start: [T; 2],
    line_end: [T; 2],
    output: &mut [[T; 2]],
) -> Result<usize, PolygonToolsError> {
    validate(vertices, "vertices")?;
    for value in line_start {
        check_finite("line_start", value)?;
    }
    for value in line_end {
        check_finite("line_end", value)?;
    }
    if line_start == line_end {
        return Err(invalid("line_end", "must differ from line_start").into());
    }
    cut(vertices, line_start, line_end, output, "output")
}
fn visit<T: Float>(
    v: &[[T; 2]],
    a: [T; 2],
    b: [T; 2],
    mut emit: impl FnMut([T; 2]),
) -> Result<usize, PolygonToolsError> {
    let mut count = 0;
    for (&p, &q) in v.iter().zip(v.iter().cycle().skip(1)) {
        let (dp, dq) = (cross(a, b, p)?, cross(a, b, q)?);
        if dp >= T::ZERO {
            emit(p);
            count += 1;
        }
        if (dp < T::ZERO && dq > T::ZERO) || (dp > T::ZERO && dq < T::ZERO) {
            let t = finite(dp / finite(dp - dq)?)?;
            let [px, py] = p;
            let [qx, qy] = q;
            emit([
                finite(px + finite(t * finite(qx - px)?)?)?,
                finite(py + finite(t * finite(qy - py)?)?)?,
            ]);
            count += 1;
        }
    }
    Ok(count)
}
fn cut<T: Float>(
    v: &[[T; 2]],
    a: [T; 2],
    b: [T; 2],
    out: &mut [[T; 2]],
    name: &'static str,
) -> Result<usize, PolygonToolsError> {
    let count = visit(v, a, b, |_| {})?;
    if count < 3 {
        return Ok(0);
    }
    capacity(name, out.len(), count)?;
    let mut slots = out.iter_mut();
    visit(v, a, b, |p| {
        if let Some(slot) = slots.next() {
            *slot = p;
        }
    })?;
    let ring = out
        .get(..count)
        .ok_or_else(|| invalid(name, "missing output"))?;
    // Multiple retained boundary runs create crossing or overlapping cut-line connectors.
    match validate(ring, "output") {
        Ok(_) => Ok(count),
        Err(crate::Error::NotFinite) => Err(crate::Error::NotFinite.into()),
        Err(_) => Err(PolygonToolsError::Disconnected),
    }
}

/// Clip a simple polygon against a strictly convex polygon, returning the vertex count.
/// # Usage
/// Coordinates use one length unit. Both input rings follow the half-plane function's
/// rules; `clip` is strictly convex, with either orientation. Provide two scratch buffers
/// for intermediate rings. Empty and boundary-only results return zero vertices.
/// f32/f64 arithmetic; citation: repeated affine half-plane cuts, no source read.
/// # Examples
/// ```
/// use ricemath_arch_geom::polygon_clip_convex;
/// let v = [[0.0_f64,0.0],[2.0,0.0],[0.0,2.0]];
/// assert_eq!(polygon_clip_convex(&v,&v,&mut [[0.0;2];4],&mut [[0.0;2];4],&mut [[0.0;2];4]),Ok(3));
/// ```
/// # Errors
/// Geometry errors reject invalid rings, a nonconvex clip, or nonfinite arithmetic.
/// Scratch buffer errors give the required count at the current cut; output errors give
/// the final count. Output is written only on success. Scratch can change on errors.
/// A disconnected intermediate cut is rejected, even if later cuts would discard a component.
/// # How it fits
///
/// Call [`polygon_clip_half_plane`] instead to clip against one line. Call [`polygon_props`](crate::polygon_props) after it to find the area of the result.
///
/// # See also
/// [`polygon_clip_half_plane`], [`crate::polygon_props`].
/// # References
///
/// Method: `docs/methods/polygon_clip.md#polygon_clip_convex`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn polygon_clip_convex<T: Float>(
    vertices: &[[T; 2]],
    clip: &[[T; 2]],
    output: &mut [[T; 2]],
    scratch_a: &mut [[T; 2]],
    scratch_b: &mut [[T; 2]],
) -> Result<usize, PolygonToolsError> {
    validate(vertices, "vertices")?;
    let sign = validate(clip, "clip")?;
    for ((&a, &b), &c) in clip
        .iter()
        .zip(clip.iter().cycle().skip(1))
        .zip(clip.iter().cycle().skip(2))
    {
        if sign * cross(a, b, c)? <= T::ZERO {
            return Err(invalid("clip", "must be strictly convex").into());
        }
    }
    capacity("scratch_a", scratch_a.len(), vertices.len())?;
    for (slot, &p) in scratch_a.iter_mut().zip(vertices) {
        *slot = p;
    }
    let mut count = vertices.len();
    for (&a, &b) in clip.iter().zip(clip.iter().cycle().skip(1)) {
        if count == 0 {
            return Ok(0);
        }
        let input = scratch_a
            .get(..count)
            .ok_or_else(|| invalid("scratch_a", "missing vertices"))?;
        let (a, b) = if sign > T::ZERO { (a, b) } else { (b, a) };
        count = cut(input, a, b, scratch_b, "scratch_b")?;
        capacity("scratch_a", scratch_a.len(), count)?;
        for (slot, &p) in scratch_a.iter_mut().zip(scratch_b.iter()).take(count) {
            *slot = p;
        }
    }
    capacity("output", output.len(), count)?;
    for (slot, &p) in output.iter_mut().zip(scratch_a.iter()).take(count) {
        *slot = p;
    }
    Ok(count)
}
