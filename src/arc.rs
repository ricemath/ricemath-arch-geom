//! Circular arcs and segment areas from a chord and rise or a radius and central angle.
//!
//! Lengths use one caller-selected unit; areas use its square and angles are in radians.
//! The rise can exceed half the chord, describing an arc larger than a semicircle.
//! Segment areas use the series for `angle - sin(angle)` below one radian to avoid
//! cancellation for nearly flat arcs. Multiplication by the radius is staged to avoid
//! squaring a large radius before multiplying by a small segment factor.

use crate::error::{Error, check_finite, check_positive, finite, invalid};
use crate::float::Float;

/// The geometry of a circular arc and the segment between the arc and its chord.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcSegment<T> {
    /// Radius of the circle, in the caller's length unit; finite and > 0. Example: 1.25 for a chord 2 and rise 0.5.
    ///
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub radius: T,
    /// Central angle of the arc, in radians, in `(0, 2 pi)`. Example: `pi` for a half circle.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub angle: T,
    /// Straight distance between the arc's ends, in the length unit; >= 0. Example: 2 for a half circle of radius 1.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub chord: T,
    /// Largest distance from the chord to the arc, in the length unit; >= 0. Example: 1 for a half circle of radius 1.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub rise: T,
    /// Length along the arc, in the length unit; `radius * angle`. Example: `pi` for a half circle of radius 1.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub arc_length: T,
    /// Area between the chord and the arc, in the length unit squared; >= 0. Example: `pi / 2` for a half circle of radius 1.
    /// Each field is evaluated in the caller's type `T` (D45); no citation is attached (`read: none`).
    ///
    /// Range: finite values; the checks of the function reject any other input.
    pub area: T,
}

/// The power series of `a - sin(a)`, including at most twelve correction terms.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn segment_series<T: Float>(a: T) -> T {
    let q = a * a;
    let mut t = a * q / T::from_u32(6);
    let mut s = t;
    for k in 1..=12 {
        t = -t * q / T::from_u32((2 * k + 2) * (2 * k + 3));
        s = s + t;
        if t.abs() <= T::EPSILON * s.abs() {
            break;
        }
    }
    s
}

/// The segment factor, using the series below one radian.
///
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn seg<T: Float>(a: T) -> T {
    if a < T::ONE {
        segment_series(a)
    } else {
        a - a.sin()
    }
}

/// Completes the geometry and checks every result field for finiteness.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn segment<T: Float>(radius: T, angle: T, chord: T, rise: T) -> Result<ArcSegment<T>, Error> {
    let arc_length = radius * angle;
    let area = ((radius * seg(angle)) * radius) * T::HALF;
    Ok(ArcSegment {
        radius: finite(radius)?,
        angle: finite(angle)?,
        chord: finite(chord)?,
        rise: finite(rise)?,
        arc_length: finite(arc_length)?,
        area: finite(area)?,
    })
}

/// Computes a circular arc from its positive, finite `chord` and `rise`.
///
/// With `h = chord / 2`, the radius is `(h * (h / rise) + rise) / 2` and the
/// angle is `4 * atan(rise / h)`. Arc length is `radius * angle`; segment area is
/// `radius^2 * (angle - sin(angle)) / 2`, evaluated with a series below one radian.
///
/// # Usage
///
/// Use this when you know the chord (span) and the rise (sagitta) of an arc, for example a
/// curved head or an arched opening. Use
/// [`arc_from_radius_angle`] when the radius and the angle
/// are known instead. `chord` and `rise` are lengths in one unit, finite and greater than
/// 0. The angle is in radians. Use `f64` for a very shallow arc (a small `rise / chord`);
/// `f32` loses digits in the radius. Common mistake: a rise that is more than half the
/// chord is a major arc; the function accepts it.
///
/// # Errors
///
/// `InvalidInput` names `"chord"` or `"rise"` when it is not finite and greater
/// than zero, checked in that order. `NotFinite` means a result field is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::arc_from_chord_rise;
/// let arc = arc_from_chord_rise(4.0_f64, 2.0).unwrap();
/// assert!((arc.radius - 2.0).abs() < 1e-14);
/// assert!((arc.angle - core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`arc_from_radius_angle`]: from a radius and an angle.
///
/// Citation status: none cited; no source text was read (read: none).
pub fn arc_from_chord_rise<T: Float>(chord: T, rise: T) -> Result<ArcSegment<T>, Error> {
    check_positive("chord", chord)?;
    check_positive("rise", rise)?;
    let h = chord * T::HALF;
    let radius = (h * (h / rise) + rise) * T::HALF;
    let angle = T::from_u32(4) * (rise / h).atan();
    segment(radius, angle, chord, rise)
}

/// Computes a circular arc from a positive, finite `radius` and an `angle` in `(0, 2 pi)`.
///
/// The chord is `2 * radius * sin(angle / 2)` and the rise is
/// `2 * radius * sin(angle / 4)^2`. Arc length is `radius * angle`; segment area is
/// `radius^2 * (angle - sin(angle)) / 2`, evaluated with a series below one radian.
/// Angles are finite radians and the upper bound is the floating-point type's `TAU`.
///
/// # Usage
///
/// Use this when you know the radius and the central angle of an arc. Use
/// [`arc_from_chord_rise`] when the chord and the rise are
/// known instead. `radius` is a length, finite and greater than 0. `angle` is in radians,
/// in `(0, 2 pi)`. Common mistake: passing degrees. Convert with `deg * PI / 180` first.
///
/// # Errors
///
/// `InvalidInput` names `"radius"` when it is not finite and greater than zero,
/// or `"angle"` when it is not finite or outside `(0, 2 pi)`, checked in that order.
/// `NotFinite` means a result field is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::arc_from_radius_angle;
/// let arc = arc_from_radius_angle(2.0_f64, core::f64::consts::PI).unwrap();
/// assert!((arc.chord - 4.0).abs() < 1e-14);
/// assert!((arc.rise - 2.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`arc_from_chord_rise`]: from a chord and a rise.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn arc_from_radius_angle<T: Float>(radius: T, angle: T) -> Result<ArcSegment<T>, Error> {
    check_positive("radius", radius)?;
    check_finite("angle", angle)?;
    if angle <= T::ZERO || angle >= T::TAU {
        return Err(invalid("angle", "must be in (0, 2 pi)"));
    }
    let s4 = (angle * T::from_f64(0.25)).sin();
    let chord = T::TWO * radius * (angle * T::HALF).sin();
    let rise = T::TWO * radius * s4 * s4;
    segment(radius, angle, chord, rise)
}

#[cfg(test)]
mod tests {
    use super::segment_series;
    use crate::float::Float;

    #[test]
    fn series_agrees_at_one() {
        let a = 1.0_f64;
        let direct = a - Float::sin(a);
        assert!(Float::abs(segment_series(a) - direct) <= 8.0 * f64::EPSILON * direct);
    }
}
