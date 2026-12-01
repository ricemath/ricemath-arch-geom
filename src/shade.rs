//! Sun-shading geometry for a wall, an infinitely long overhang and an infinitely tall fin.
//!
//! The caller supplies the sun altitude and both azimuths in one convention. All angles are
//! radians and all lengths use one unit. Horizontal shadow angles wrap to `(-pi, pi]`;
//! vertical shadow angles describe the sun ray in the vertical plane normal to the wall.
//! Shading fractions clamp to `[0, 1]`. The caller selects the fin on the sun side.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// Shadow angles of the sun relative to the outward normal of a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowAngles<T> {
    /// Azimuth difference in radians, reduced to `(-pi, pi]`.
    pub horizontal: T,
    /// Profile angle in radians, from the ray projected normal to the wall.
    pub vertical: T,
    /// True when the sun is above the horizon and in front of the wall.
    pub facing: bool,
}

/// Computes `horizontal = wrap(azimuth - wall_azimuth)` and the profile angle
/// `atan2(sin(altitude), cos(altitude) * cos(horizontal))`.
///
/// Inputs are finite: altitude in `[-pi/2, pi/2]`, both azimuths in `[-TAU, TAU]`.
/// The wall azimuth describes its outward normal, in the sun azimuth convention.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if a result
/// is not finite.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::shade::shadow_angles;
/// let s = shadow_angles(0.5_f64, 0.0, 0.0).unwrap();
/// assert!(s.facing);
/// assert!((s.vertical - 0.5).abs() < 1e-15);
/// ```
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
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::shade::overhang_shade;
/// let f = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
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
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// projection overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::shade::overhang_projection;
/// let p = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5).unwrap();
/// assert!((p - 1.0).abs() < 1e-15);
/// ```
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
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::shade::fin_shade;
/// let f = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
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
fn clamp_fraction<T: Float>(v: T) -> T {
    let v = if v > T::ZERO { v } else { T::ZERO };
    if v < T::ONE { v } else { T::ONE }
}
