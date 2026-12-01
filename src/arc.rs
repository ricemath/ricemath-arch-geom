//! Circular arcs: the radius, the central angle, the arc length and the area of a circular
//! segment, from a chord and a rise or from a radius and an angle (arches, curved walls, bays).
//!
//! Status: planned. Row `ARC-SEGMENT` writes this module and its test file `tests/arc.rs`, and
//! sets `status: implemented` in `spec/arc.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). The struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` and a doc line on each field:
//!
//! ```text
//! pub struct ArcSegment<T> { pub radius: T, pub angle: T, pub chord: T, pub rise: T, pub arc_length: T, pub area: T }
//! pub fn arc_from_chord_rise<T: Float>(chord: T, rise: T) -> Result<ArcSegment<T>, Error>
//! pub fn arc_from_radius_angle<T: Float>(radius: T, angle: T) -> Result<ArcSegment<T>, Error>
//! ```
//!
//! A circular arc of radius `radius` spans the central angle `angle` (radians, in `(0, 2 pi)`;
//! more than pi when the rise is more than half the chord). `chord` is the straight distance
//! between its ends, `rise` the largest distance from the chord to the arc, `arc_length` the
//! length of the arc, `area` the area between the chord and the arc (the circular segment).
//! Relations: `tan(angle / 4) = 2 rise / chord`, `radius = (chord^2 / 4 + rise^2) / (2 rise)`,
//! `area = radius^2 (angle - sin(angle)) / 2`. For a small angle, `angle - sin(angle)` cancels:
//! below 1 it comes from its series. Method (the fixtures were measured with this operation
//! order):
//!
//! ```text
//! seg(a) (private):  a < 1:  q = a * a;  t = a * q / from_u32(6);  s = t
//!                        for k in 1..=12:  t = -t * q / from_u32((2k + 2) * (2k + 3));  s = s + t
//!                                          if t.abs() <= EPSILON * s.abs() { break }
//!                        give s
//!                    else:  a - a.sin()
//! arc_from_chord_rise:  h = chord * HALF;  radius = (h * (h / rise) + rise) * HALF
//!                       angle = from_u32(4) * (rise / h).atan()
//! arc_from_radius_angle:  s4 = (angle * from_f64(0.25)).sin()
//!                         chord = TWO * radius * (angle * HALF).sin();  rise = TWO * radius * s4 * s4
//! both:  arc_length = radius * angle;  area = ((radius * seg(angle)) * radius) * HALF
//!        NotFinite when one of the fields is not finite
//! ```
//!
//! Inputs, in the order of the arguments: `chord`, `rise`, `radius` finite and > 0; `angle`
//! finite with `0 < angle < TAU` (`InvalidInput` `"angle"`, `"must be in (0, 2 pi)"`).
//! `InvalidInput` with the argument name.
//!
//! Fixture rows: `arc_from_chord_rise` (`args` = `chord,rise`), `arc_from_radius_angle`
//! (`args` = `radius,angle`); `index` 0 to 5 in the field order. The hard cases: a rise of
//! 1e-12 of the chord (the series), a semicircle, more than a semicircle, an angle near 2 pi,
//! an `f32` radius that overflows (`NotFinite`).
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! finite}`. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
