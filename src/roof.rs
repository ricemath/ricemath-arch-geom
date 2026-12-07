//! The hip or valley of two roof planes over a square corner, the area of a roof plane, and
//! the area of a gable end.
//!
//! Two walls meet at a right angle. Plane A is `z = pitch_a * y` (the distance `y` from wall
//! A) and plane B is `z = pitch_b * x`. They meet on one line. That line is a hip or a valley:
//! the lengths, the pitch, the plan angle and the angle between the plane normals are the
//! same. Up to the height `rise` above the plates, [`hip_valley`] gives that line.
//! [`roof_surface_area`] is the sloped area of one plane over a plan area. [`gable_end_area`]
//! is the triangular wall under a symmetric roof.
//!
//! The functions are unit-neutral. Angles are in radians. A pitch is the rise per unit of
//! horizontal run. The operation order is the one the fixture rows were measured with:
//!
//! ```text
//! hip_valley:  ra = rise / pitch_a;  rb = rise / pitch_b;  plan_length = ra.hypot(rb)
//!              length = plan_length.hypot(rise);  pitch = rise / plan_length
//!              plan_angle = pitch_b.atan2(pitch_a)
//!              dihedral = pitch_a.hypot(pitch_b).hypot(pitch_a * pitch_b).atan()
//! roof_surface_area:  plan_area * ONE.hypot(pitch)
//! gable_end_area:     a = span * HALF;  a * a * pitch
//! ```
//!
//! `rise`, `pitch_a`, `pitch_b`, `plan_area` and `span` are finite and greater than 0. The
//! pitch of [`roof_surface_area`] and [`gable_end_area`] is finite and not negative. A result
//! that is not finite in the type is [`crate::Error::NotFinite`].

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The hip or valley line of two roof planes meeting over a corner, up to `rise`.
///
/// `plan_length` is the length of the line in plan. `length` is its true length.
/// `pitch` is `rise / plan_length`. `plan_angle` is the angle in plan from wall A.
/// `dihedral` is the angle between the normals of the two planes.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HipValley<T> {
    /// The length of the intersection line in plan.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub plan_length: T,
    /// The true length `hypot(plan_length, rise)`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub length: T,
    /// The pitch of the line, `rise / plan_length`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub pitch: T,
    /// The plan angle from wall A, in radians.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub plan_angle: T,
    /// The angle between the plane normals, in radians.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub dihedral: T,
}

/// The hip or valley where the planes of pitch `pitch_a` and `pitch_b` meet, up to `rise`.
///
/// Wall A and wall B meet at a right angle. The runs from the corner to each plate, at the
/// height `rise`, are `rise / pitch_a` and `rise / pitch_b`. The line is the diagonal of that
/// rectangle in plan, and the space diagonal in three dimensions.
/// Formula: `plan_length = hypot(rise / pitch_a, rise / pitch_b)`,
/// `length = hypot(plan_length, rise)`, `pitch = rise / plan_length`,
/// `plan_angle = atan2(pitch_b, pitch_a)`,
/// `dihedral = atan(hypot(hypot(pitch_a, pitch_b), pitch_a * pitch_b))`.
/// `rise`, `pitch_a` and `pitch_b` are finite and greater than 0.
/// Operation order: `ra = rise / pitch_a`, `rb = rise / pitch_b`,
/// `plan_length = ra.hypot(rb)`, `length = plan_length.hypot(rise)`,
/// `pitch = rise / plan_length`, `plan_angle = pitch_b.atan2(pitch_a)`,
/// `dihedral = pitch_a.hypot(pitch_b).hypot(pitch_a * pitch_b).atan()`.
///
/// # Usage
///
/// Use this for the true length and angles of a hip or valley where two roof planes of
/// known pitch meet. Use [`rafter_length`](crate::rafter_length) for a common rafter on one
/// plane. `rise` is a height and `pitch_a`, `pitch_b` are `rise / run` of the two planes,
/// all finite and greater than 0. The plan length and the length come out in the unit of
/// `rise`. Common mistake: giving angles instead of pitches; use
/// [`pitch_from_angle`](crate::pitch_from_angle) first. Use `f64` for a very steep plane;
/// `f32` overflows when the plan length exceeds its range.
///
/// # Errors
///
/// `InvalidInput` `"rise"` when the rise is not finite and greater than 0; `"pitch_a"` when
/// that pitch is not finite and greater than 0; `"pitch_b"` when that pitch is not finite and
/// greater than 0. `NotFinite` when one of the five fields is not finite in the type (an `f32`
/// plan length above the largest `f32` is this case).
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::hip_valley;
/// // Rise 1 and equal pitches of 1: plan length sqrt(2), true length sqrt(3), angle pi/4.
/// let h = hip_valley(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((h.plan_length - core::f64::consts::SQRT_2).abs() < 1e-12);
/// assert!((h.length - 3.0_f64.sqrt()).abs() < 1e-12);
/// assert!((h.plan_angle - core::f64::consts::FRAC_PI_4).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`rafter_length`](crate::rafter_length): a common rafter.
/// - [`pitch_from_angle`](crate::pitch_from_angle): angle to pitch.
/// - [`roof_surface_area`]: area of a plane.
///
/// Citation status: none cited; no source text was read (read: none).
pub fn hip_valley<T: Float>(rise: T, pitch_a: T, pitch_b: T) -> Result<HipValley<T>, Error> {
    check_positive("rise", rise)?;
    check_positive("pitch_a", pitch_a)?;
    check_positive("pitch_b", pitch_b)?;
    let ra = rise / pitch_a;
    let rb = rise / pitch_b;
    let plan_length = ra.hypot(rb);
    let length = plan_length.hypot(rise);
    let pitch = rise / plan_length;
    let plan_angle = pitch_b.atan2(pitch_a);
    let dihedral = pitch_a.hypot(pitch_b).hypot(pitch_a * pitch_b).atan();
    Ok(HipValley {
        plan_length: finite(plan_length)?,
        length: finite(length)?,
        pitch: finite(pitch)?,
        plan_angle: finite(plan_angle)?,
        dihedral: finite(dihedral)?,
    })
}

/// The hip or valley over a corner in `(0, pi)` radians. Wall A follows the x axis;
/// wall B leaves it at `corner`. Planes: `z = pitch_a * y` and
/// `z = pitch_b * (x * sin(corner) - y * cos(corner))`.
/// Operation order in `T`: `ra=rise/pitch_a; rb=rise/pitch_b; s=sin(corner); c=cos(corner);`
/// `x=(rb+ra*c)/s; plan_length=hypot(x,ra); length=hypot(plan_length,rise);`
/// `pitch=rise/plan_length; plan_angle=atan2(ra,x); product=pitch_a*pitch_b;`
/// `cross=hypot(hypot(pitch_a+pitch_b*c,pitch_b*s),product*s); dot=1-product*c;`
/// `dihedral=atan2(cross,dot)` is between up normals `(0,-pitch_a,1)`, `(-pitch_b*s,pitch_b*c,1)`.
///
/// # Usage
///
/// Lengths use the unit of `rise`; pitches are rise/run. Give the interior corner in
/// radians. Near endpoints, rounding can strongly affect the plan run.
///
/// # Errors
///
/// `InvalidInput` names `"rise"`, `"pitch_a"`, then `"pitch_b"` for nonfinite or
/// nonpositive inputs, or `"corner"` outside finite `(0, T::PI)`.
/// `NotFinite` means an intermediate or result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::roof::hip_valley_at_corner;
/// let h = hip_valley_at_corner(2.0_f64, 0.5, 0.5, 1.0).unwrap();
/// assert!((h.plan_angle - 0.5).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`hip_valley`] for right corners; [`roof_surface_area`] for one roof plane.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn hip_valley_at_corner<T: Float>(
    rise: T,
    pitch_a: T,
    pitch_b: T,
    corner: T,
) -> Result<HipValley<T>, Error> {
    check_positive("rise", rise)?;
    check_positive("pitch_a", pitch_a)?;
    check_positive("pitch_b", pitch_b)?;
    if !corner.is_finite() || corner <= T::ZERO || corner >= T::PI {
        return Err(invalid("corner", "must be finite and between 0 and pi"));
    }
    let ra = finite(rise / pitch_a)?;
    let rb = finite(rise / pitch_b)?;
    let s = corner.sin();
    let c = corner.cos();
    let x = finite((rb + ra * c) / s)?;
    let plan_length = finite(x.hypot(ra))?;
    let product = finite(pitch_a * pitch_b)?;
    let cross = (pitch_a + pitch_b * c).hypot(pitch_b * s);
    let cross = finite(cross.hypot(product * s))?;
    let dot = finite(T::ONE - product * c)?;
    Ok(HipValley {
        plan_length,
        length: finite(plan_length.hypot(rise))?,
        pitch: finite(rise / plan_length)?,
        plan_angle: finite(ra.atan2(x))?,
        dihedral: finite(cross.atan2(dot))?,
    })
}

/// The sloped area `plan_area * sqrt(1 + pitch^2)` of a roof plane.
///
/// `plan_area` is the area of the plane in plan and `pitch` is the pitch of the plane.
/// `plan_area` is finite and greater than 0. `pitch` is finite and not negative.
/// Operation order: `plan_area * ONE.hypot(pitch)`.
///
/// # Usage
///
/// Use this to turn the plan area of a roof plane into its sloped area, for example for
/// roofing material. Use [`gable_end_area`] for the triangular wall
/// under a gable. `plan_area` is greater than 0 and `pitch` is `rise / run` and not
/// negative, both finite. Common mistake: giving the sloped area as `plan_area`, which
/// counts the slope twice.
///
/// # Errors
///
/// `InvalidInput` `"plan_area"` when the plan area is not finite and greater than 0;
/// `"pitch"` when the pitch is not finite and not negative. `NotFinite` when the area
/// overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::roof_surface_area;
/// // Plan area 3 and pitch 4/3 (a 3-4-5 slope): the roof area is 5.
/// let a = roof_surface_area(3.0_f64, 4.0 / 3.0).unwrap();
/// assert!((a - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`slope_factor`](crate::slope_factor): the factor alone.
/// - [`gable_end_area`]: the gable wall area.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn roof_surface_area<T: Float>(plan_area: T, pitch: T) -> Result<T, Error> {
    check_positive("plan_area", plan_area)?;
    check_nonnegative("pitch", pitch)?;
    finite(plan_area * T::ONE.hypot(pitch))
}

/// The triangular gable-end area `span^2 * pitch / 4`.
///
/// The roof is symmetric over the span `span`, so each side rises `pitch * span / 2` and the
/// wall is a triangle. `span` is finite and greater than 0. `pitch` is finite and not
/// negative. Operation order: `a = span * HALF`, then `a * a * pitch`.
///
/// # Usage
///
/// Use this for the area of the triangular wall at the end of a symmetric gable roof. Use
/// [`roof_surface_area`] for the roof plane itself. `span` is the
/// width of the wall, greater than 0; `pitch` is `rise / run`, not negative, both finite.
/// Common mistake: the span is the full width, not the run of one side.
///
/// # Errors
///
/// `InvalidInput` `"span"` when the span is not finite and greater than 0; `"pitch"` when the
/// pitch is not finite and not negative. `NotFinite` when the area overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::gable_end_area;
/// // Span 8 and pitch 1/2: the triangle has area 8.
/// let a = gable_end_area(8.0_f64, 0.5).unwrap();
/// assert!((a - 8.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`roof_surface_area`]: the roof plane area.
/// - [`slope_factor`](crate::slope_factor): the slope factor.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn gable_end_area<T: Float>(span: T, pitch: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_nonnegative("pitch", pitch)?;
    let a = span * T::HALF;
    finite(a * a * pitch)
}
