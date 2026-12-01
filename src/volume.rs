//! Volume takeoffs: the prismoidal formula, the average end area, frustums of pyramids and
//! cones, and spherical caps (domes).
//!
//! Status: planned. Row `VOLUME-TAKEOFF` writes this module and its test file
//! `tests/volume.rs`, and sets `status: implemented` in `spec/volume.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn prismoidal_volume<T: Float>(a1: T, am: T, a2: T, length: T) -> Result<T, Error>
//! pub fn average_end_area_volume<T: Float>(a1: T, a2: T, length: T) -> Result<T, Error>
//! pub fn frustum_volume<T: Float>(a1: T, a2: T, height: T) -> Result<T, Error>
//! pub fn cone_frustum_volume<T: Float>(r1: T, r2: T, height: T) -> Result<T, Error>
//! pub fn spherical_cap_volume<T: Float>(radius: T, height: T) -> Result<T, Error>
//! ```
//!
//! `prismoidal_volume`: the end areas `a1`, `a2` and the mid area `am` of a solid of length
//! `length` (exact when the area is a polynomial of degree at most 3 along the length).
//! `average_end_area_volume`: the earthwork rule (exact for a linear area). `frustum_volume`:
//! two similar parallel sections at the distance `height` (pyramid or cone frustum; `a2 = 0` is
//! a pyramid). `cone_frustum_volume`: circular radii `r1`, `r2`. `spherical_cap_volume`: the cap
//! of height `height` of a sphere of radius `radius` (`height = radius` is a hemisphere,
//! `2 radius` the sphere). Method (the fixtures were measured with this operation order):
//!
//! ```text
//! prismoidal_volume:        (a1 + from_u32(4) * am + a2) * (length / from_u32(6))
//! average_end_area_volume:  (a1 + a2) * HALF * length
//! frustum_volume:           (a1 + a2 + a1.sqrt() * a2.sqrt()) * (height / from_u32(3))
//! cone_frustum_volume:      (r1 * r1 + r1 * r2 + r2 * r2) * (height / from_u32(3)) * PI
//! spherical_cap_volume:     PI * (height * height) * (radius - height / from_u32(3))
//! NotFinite when the result is not finite.
//! ```
//!
//! Inputs, in the order of the arguments: areas `a1`, `am`, `a2` and radii `r1`, `r2` finite
//! and >= 0; `length` and `height` (of the solids) finite and > 0; `radius` finite and > 0;
//! the cap `height` finite and in `[0, 2 radius]` (`InvalidInput` `"height"`, `"must be in
//! [0, 2 radius]"`). `InvalidInput` with the argument name.
//!
//! Fixture rows: each function by its name, `args` in the order of the signature, `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}`. No slice indexing in `src/` (the lint `indexing_slicing` is an
//! error).
