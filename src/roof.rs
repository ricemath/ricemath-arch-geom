//! Roofs: the hip or valley line where two roof planes meet over a square corner, the surface
//! area of a roof plane, and the area of a gable end wall.
//!
//! Status: planned. Row `ROOF-HIP-VALLEY` writes this module and its test file
//! `tests/roof.rs`, and sets `status: implemented` in `spec/roof.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). The struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` and a doc line on each field:
//!
//! ```text
//! pub struct HipValley<T> { pub plan_length: T, pub length: T, pub pitch: T, pub plan_angle: T, pub dihedral: T }
//! pub fn hip_valley<T: Float>(rise: T, pitch_a: T, pitch_b: T) -> Result<HipValley<T>, Error>
//! pub fn roof_surface_area<T: Float>(plan_area: T, pitch: T) -> Result<T, Error>
//! pub fn gable_end_area<T: Float>(span: T, pitch: T) -> Result<T, Error>
//! ```
//!
//! Two walls A and B meet at a right angle in plan. Roof plane A rises with the pitch `pitch_a`
//! away from wall A, plane B with `pitch_b` away from wall B; they meet on the hip (or the
//! valley: the same line, the same lengths). Up to the height `rise` above the wall plates, the
//! line has the plan length `plan_length`, the true length `length`, the pitch `pitch` (rise /
//! plan length), the plan angle `plan_angle` from wall A (pi/4 for equal pitches), and the two
//! planes turn by the angle `dihedral` between their normals (0 for two flat planes). The roof
//! plane with the pitch `pitch` over the plan area `plan_area` has the area
//! `plan_area sqrt(1 + pitch^2)`. A gable end wall under a symmetric roof over the span `span`
//! is a triangle of area `span^2 pitch / 4`. Method (the fixtures were measured with this
//! operation order):
//!
//! ```text
//! hip_valley:  ra = rise / pitch_a;  rb = rise / pitch_b;  plan_length = ra.hypot(rb)
//!              length = plan_length.hypot(rise);  pitch = rise / plan_length
//!              plan_angle = pitch_b.atan2(pitch_a)
//!              dihedral = pitch_a.hypot(pitch_b).hypot(pitch_a * pitch_b).atan()
//!              NotFinite when one of the fields is not finite
//! roof_surface_area:  plan_area * ONE.hypot(pitch)
//! gable_end_area:     a = span * HALF;  a * a * pitch
//! ```
//!
//! Inputs, in the order of the arguments: `rise`, `pitch_a`, `pitch_b`, `plan_area`, `span`
//! finite and > 0; `pitch` (of `roof_surface_area` and `gable_end_area`) finite and >= 0.
//! `InvalidInput` with the argument name; `NotFinite` when a result is not finite.
//!
//! Fixture rows: `hip_valley` (`args` = `rise,pitch_a,pitch_b`; `index` 0 to 4 in the field
//! order), `roof_surface_area` (`plan_area,pitch`), `gable_end_area` (`span,pitch`), `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}`. No slice indexing in `src/` (the lint `indexing_slicing` is an
//! error).
