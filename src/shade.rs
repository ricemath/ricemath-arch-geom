//! Sun-shading geometry for a wall, an infinitely long overhang and an infinitely tall fin.
//!
//! The caller supplies the sun altitude and both azimuths in one convention. All angles are
//! radians and all lengths use one unit. Horizontal shadow angles wrap to `(-pi, pi]`;
//! vertical shadow angles describe the sun ray in the vertical plane normal to the wall.
//! Shading fractions clamp to `[0, 1]`. The caller selects the fin on the sun side.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// Shadow angles of the sun relative to the outward normal of a wall.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowAngles<T> {
    /// Azimuth difference in radians, reduced to `(-pi, pi]`.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub horizontal: T,
    /// Profile angle in radians, from the ray projected normal to the wall.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub vertical: T,
    /// True when the sun is above the horizon and in front of the wall.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub facing: bool,
}

/// Computes `horizontal = wrap(azimuth - wall_azimuth)` and the profile angle
/// `atan2(sin(altitude), cos(altitude) * cos(horizontal))`.
///
/// Inputs are finite: altitude in `[-pi/2, pi/2]`, both azimuths in `[-TAU, TAU]`.
/// The wall azimuth describes its outward normal, in the sun azimuth convention.
///
/// # Usage
///
/// Use this to get the angles that the shading functions need from the sun position and the
/// wall direction. Pass its `vertical` to [`overhang_shade`] and its
/// `horizontal` to [`fin_shade`]. `altitude` is in `[-pi/2, pi/2]` and
/// both azimuths are in `[-TAU, TAU]`, all in radians. Common mistake: degrees instead of
/// radians, or a wall azimuth that points along the wall instead of along its outward
/// normal. The `facing` flag is false when the sun is behind the wall.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if a result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::shadow_angles;
/// let s = shadow_angles(0.5_f64, 0.0, 0.0).unwrap();
/// assert!(s.facing);
/// assert!((s.vertical - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`overhang_shade`]: use the vertical angle.
/// - [`fin_shade`]: use the horizontal angle.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn shadow_angles<T: Float>(
    altitude: T,
    azimuth: T,
    wall_azimuth: T,
) -> Result<ShadowAngles<T>, Error> {
    check_finite("altitude", altitude)?;
    if altitude < -T::FRAC_PI_2 || altitude > T::FRAC_PI_2 {
        return Err(invalid("altitude", "must be in [-pi/2, pi/2]"));
    }
    check_finite("azimuth", azimuth)?;
    if azimuth < -T::TAU || azimuth > T::TAU {
        return Err(invalid("azimuth", "must be in [-TAU, TAU]"));
    }
    check_finite("wall_azimuth", wall_azimuth)?;
    if wall_azimuth < -T::TAU || wall_azimuth > T::TAU {
        return Err(invalid("wall_azimuth", "must be in [-TAU, TAU]"));
    }
    let mut d = azimuth - wall_azimuth;
    if d > T::PI {
        d = d - T::TAU;
    }
    if d > T::PI {
        d = d - T::TAU;
    }
    if d <= -T::PI {
        d = d + T::TAU;
    }
    if d <= -T::PI {
        d = d + T::TAU;
    }
    let cd = d.cos();
    let vertical = altitude.sin().atan2(altitude.cos() * cd);
    Ok(ShadowAngles {
        horizontal: finite(d)?,
        vertical: finite(vertical)?,
        facing: altitude > T::ZERO && cd > T::ZERO,
    })
}

/// Fraction of window height shaded: `clamp((projection * tan(vertical_angle) - gap) /
/// height, 0, 1)` for an infinitely long overhang.
///
/// All inputs are finite; projection and height are greater than zero, gap is nonnegative,
/// and vertical angle is in `[0, pi/2)` radians.
///
/// # Usage
///
/// Use this for the share of a window height that a horizontal overhang shades. Use
/// [`overhang_projection`] for the reverse: the projection
/// needed for a share. `projection`, `height` greater than 0, `gap` not negative, in one
/// unit; `vertical_angle` is the profile angle in radians in `[0, pi/2)`, for example from
/// [`shadow_angles`]. Common mistake: the plain altitude is not the
/// profile angle when the sun is off the wall normal.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::overhang_shade;
/// let f = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`overhang_projection`]: the inverse: projection for a fraction.
/// - [`fin_shade`]: a vertical fin.
/// - [`shadow_angles`]: the angles.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn overhang_shade<T: Float>(
    projection: T,
    gap: T,
    height: T,
    vertical_angle: T,
) -> Result<T, Error> {
    check_positive("projection", projection)?;
    check_nonnegative("gap", gap)?;
    check_positive("height", height)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle < T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in [0, pi/2)"));
    }
    let v = (projection * vertical_angle.tan() - gap) / height;
    finite(clamp_fraction(v))
}

/// Overhang projection `(gap + fraction * height) / tan(vertical_angle)` needed to shade
/// a fraction of window height.
///
/// All inputs are finite; gap is nonnegative, height is greater than zero, vertical angle
/// is in `(0, pi/2)` radians, and fraction is in `[0, 1]`.
///
/// # Usage
///
/// Use this to find how far an overhang must project to shade a fraction of a window
/// height. Use [`overhang_shade`] to find the fraction for a given
/// projection. `gap` is not negative, `height` is greater than 0, `vertical_angle` is in
/// `(0, pi/2)` radians, and `fraction` is in `[0, 1]`. Common mistake: a fraction in
/// percent; give `0.5`, not `50`.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// projection overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::overhang_projection;
/// let p = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5).unwrap();
/// assert!((p - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`overhang_shade`]: the inverse: fraction for a projection.
/// - [`shadow_angles`]: the vertical angle.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn overhang_projection<T: Float>(
    gap: T,
    height: T,
    vertical_angle: T,
    fraction: T,
) -> Result<T, Error> {
    check_nonnegative("gap", gap)?;
    check_positive("height", height)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle <= T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in (0, pi/2)"));
    }
    check_finite("fraction", fraction)?;
    if fraction < T::ZERO || fraction > T::ONE {
        return Err(invalid("fraction", "must be in [0, 1]"));
    }
    finite((gap + fraction * height) / vertical_angle.tan())
}

/// Fraction of window width shaded: `clamp((projection * abs(tan(horizontal_angle)) -
/// gap) / width, 0, 1)` for an infinitely tall fin on the sun side.
///
/// All inputs are finite; projection and width are greater than zero, gap is nonnegative,
/// and the horizontal angle has absolute value less than `pi/2` radians.
///
/// # Usage
///
/// Use this for the share of a window width that a vertical fin shades on the sun side. Use
/// [`overhang_shade`] for a horizontal overhang. `projection`,
/// `width` greater than 0, `gap` not negative, in one unit; `horizontal_angle` is in
/// radians with absolute value below `pi/2`, for example from
/// [`shadow_angles`]. Common mistake: the sign of the angle is
/// ignored, so the fin must be on the sun side.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::fin_shade;
/// let f = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`overhang_shade`]: a horizontal overhang.
/// - [`shadow_angles`]: the horizontal angle.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn fin_shade<T: Float>(
    projection: T,
    gap: T,
    width: T,
    horizontal_angle: T,
) -> Result<T, Error> {
    check_positive("projection", projection)?;
    check_nonnegative("gap", gap)?;
    check_positive("width", width)?;
    check_finite("horizontal_angle", horizontal_angle)?;
    if horizontal_angle.abs() >= T::FRAC_PI_2 {
        return Err(invalid(
            "horizontal_angle",
            "must have absolute value less than pi/2",
        ));
    }
    let v = (projection * horizontal_angle.tan().abs() - gap) / width;
    finite(clamp_fraction(v))
}

/// Clamps a fraction in the operation order used by the fixture mirror.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
fn clamp_fraction<T: Float>(v: T) -> T {
    let v = if v > T::ZERO { v } else { T::ZERO };
    if v < T::ONE { v } else { T::ONE }
}

/// A horizontal plate extending past both sides of a window; lengths use one unit.
///
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiniteOverhang<T> {
    /// Depth outward from the wall, strictly positive.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub projection: T,
    /// Vertical distance above the window, nonnegative.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub gap: T,
    /// Extension past the left window edge, nonnegative.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub left: T,
    /// Extension past the right window edge, nonnegative.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub right: T,
}

/// Fraction of window area shaded by a finite horizontal overhang.
/// # Usage
/// Seen outside: window `[0,width]` by `[0,height]`; plate `y=height+gap`, `x=-left..width+right`.
/// Depth d shifts `d*tan(vertical_angle)` down and `d*tan(horizontal_angle)`
/// toward negative x. Integrate the piecewise linear height exactly by trapezoids.
/// Finite lengths: projection, width, height > 0; gap and extensions >= 0.
/// Angles: vertical `[0, pi/2)`, horizontal `(-pi/2, pi/2)`.
/// # Errors
/// Returns `InvalidInput` in order: projection, width, height, gap, left, right,
/// vertical angle, horizontal angle; `NotFinite` for intermediate overflow.
/// # Examples
/// ```
/// use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
/// let plate = FiniteOverhang { projection: 1.0, gap: 0.0, left: 0.0, right: 0.0 };
/// assert!(finite_overhang_shade(&plate, 2.0, 2.0, 0.5, 0.0).unwrap() > 0.0);
/// ```
/// # See also
/// [`overhang_shade`] for an infinitely long plate; [`fin_shade`] for a vertical fin.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn finite_overhang_shade<T: Float>(
    overhang: &FiniteOverhang<T>,
    width: T,
    height: T,
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<T, Error> {
    check_positive("projection", overhang.projection)?;
    check_positive("width", width)?;
    check_positive("height", height)?;
    check_nonnegative("gap", overhang.gap)?;
    check_nonnegative("left", overhang.left)?;
    check_nonnegative("right", overhang.right)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle < T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in [0, pi/2)"));
    }
    check_finite("horizontal_angle", horizontal_angle)?;
    if horizontal_angle.abs() >= T::FRAC_PI_2 {
        return Err(invalid(
            "horizontal_angle",
            "must have absolute value less than pi/2",
        ));
    }
    let v = vertical_angle.tan();
    let reach = finite(overhang.projection * v)?;
    if reach <= overhang.gap {
        return Ok(T::ZERO);
    }
    let t = horizontal_angle.tan().abs();
    if t == T::ZERO {
        return Ok(clamp_fraction((reach - overhang.gap) / height));
    }
    let extension = if horizontal_angle > T::ZERO {
        overhang.right
    } else {
        overhang.left
    };
    let span = finite(width + extension)?;
    let bottom = finite(overhang.gap + height)?;
    let plateau = clamp_fraction((reach - overhang.gap) / height);
    let clip = |x: T| x.max(T::ZERO).min(width);
    let full = clip(span - finite(overhang.projection.min(bottom / v) * t)?);
    let end = clip(span - overhang.gap / v * t);
    let shaded = |x: T| {
        clamp_fraction((overhang.projection.min((span - x) / t) * v - overhang.gap) / height)
    };
    finite(clamp_fraction(
        full / width * plateau
            + (end - full) / width * (shaded(full) * T::HALF + shaded(end) * T::HALF),
    ))
}
