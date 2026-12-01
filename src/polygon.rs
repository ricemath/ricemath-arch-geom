//! Polygon takeoffs: the area, the signed area, the perimeter and the centroid of a simple
//! polygon, and the volume between the polygon and a sloped plane above it.
//!
//! Status: planned. Row `POLYGON-TAKEOFF` writes this module and its test file
//! `tests/polygon.rs`, and sets `status: implemented` in `spec/polygon.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). The struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` and a doc line on each field:
//!
//! ```text
//! pub struct PolygonProps<T> { pub area: T, pub signed_area: T, pub perimeter: T, pub cx: T, pub cy: T }
//! pub fn polygon_props<T: Float>(vertices: &[[T; 2]]) -> Result<PolygonProps<T>, Error>
//! pub fn polygon_volume_under_plane<T: Float>(vertices: &[[T; 2]], z0: T, gx: T, gy: T) -> Result<T, Error>
//! ```
//!
//! The vertices `[x, y]` go once around a simple polygon (no self-crossing; this is not
//! checked), in either direction: `signed_area` is > 0 counterclockwise and < 0 clockwise,
//! `area` is its absolute value; all other results do not depend on the direction. A last
//! vertex equal to the first is allowed (its edge has zero length). The plane is
//! `z = z0 + gx x + gy y`; the volume is the integral of `z` over the polygon, `area * z(cx,
//! cy)` (negative where the plane is below 0). Method: the shoelace (Green's theorem) sums
//! about the first vertex `o`, so that a polygon far from the origin keeps its accuracy (the
//! fixtures were measured with this operation order):
//!
//! ```text
//! o = the first vertex;  s2 = sx = sy = per = 0
//! for each edge (p, q), q the next vertex (the first one after the last):
//!     ax = p.x - o.x;  ay = p.y - o.y;  bx = q.x - o.x;  by = q.y - o.y
//!     c = ax * by - bx * ay
//!     s2 = s2 + c;  sx = sx + (ax + bx) * c;  sy = sy + (ay + by) * c
//!     per = per + (q.x - p.x).hypot(q.y - p.y)
//! s2 == 0: InvalidInput "vertices", "has zero area"
//! signed_area = s2 * HALF;  area = signed_area.abs();  t = from_u32(3) * s2
//! cx = o.x + sx / t;  cy = o.y + sy / t
//! volume: zc = ((z0 + gx * o.x) + gy * o.y) + (gx * (sx / t) + gy * (sy / t));  area * zc
//! NotFinite when a result is not finite (also when a sum overflows: the sums sx and sy grow
//! with the cube of the size of the polygon).
//! ```
//!
//! Iterate with `vertices.iter().zip(vertices.iter().cycle().skip(1))` (no slice indexing).
//! Inputs, in this order: fewer than 3 vertices (`InvalidInput` `"vertices"`, `"needs at least
//! 3 vertices"`); a coordinate that is not finite (`"vertices"`, `"must be finite"`); the zero
//! area (above); then `z0`, `gx`, `gy` finite (`InvalidInput` with the argument name).
//!
//! Fixture rows: `polygon_props` (`args` = `x0,y0,x1,y1,...`; `index` 0 to 4 in the field
//! order; a row with an odd number of arguments has fewer than 3 whole vertices),
//! `polygon_volume_under_plane` (`args` = `z0,gx,gy,x0,y0,x1,y1,...`; `index` 0). The hard
//! cases: a polygon far from the origin, a nearly flat triangle, very large and very small
//! coordinates (`f32` overflow gives `NotFinite`), vertices that round to a zero area in `f32`.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, finite}`. No slice
//! indexing in `src/` (the lint `indexing_slicing` is an error).
