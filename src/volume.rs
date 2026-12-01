//! Volumes of prismoids, of earthwork by the average end area, of pyramid and cone frustums,
//! and of spherical caps.
//!
//! Each function checks its inputs in the order of its arguments, then evaluates one product.
//! The operation order is the one the fixture rows were measured with:
//!
//! - `prismoidal_volume`: `(a1 + 4 * am + a2) * (length / 6)`
//! - `average_end_area_volume`: `(a1 + a2) * (1/2) * length`
//! - `frustum_volume`: `(a1 + a2 + sqrt(a1) * sqrt(a2)) * (height / 3)`
//! - `cone_frustum_volume`: `(r1 * r1 + r1 * r2 + r2 * r2) * (height / 3) * pi`
//! - `spherical_cap_volume`: `pi * (height * height) * (radius - height / 3)`
//!
//! Areas and radii are finite and not negative. Lengths and the heights of the solids are
//! finite and greater than 0. The sphere radius is finite and greater than 0. The cap height
//! is finite and lies in `[0, 2 radius]` (equal to the radius is a hemisphere; twice the
//! radius is the sphere). A volume that is not finite in the type is [`crate::Error::NotFinite`].

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The prismoidal volume `length * (a1 + 4 * am + a2) / 6`.
///
/// `a1` and `a2` are the areas of the two ends and `am` is the area at mid-length. The value
/// is exact when the cross-section area is a polynomial of degree at most 3 along `length`.
/// The areas are finite and >= 0. `length` is finite and > 0.
/// Operation order: `(a1 + 4 * am + a2) * (length / 6)`.
///
/// # Errors
///
/// `InvalidInput` `"a1"`, `"am"` or `"a2"` when that area is not finite and >= 0; `"length"`
/// when the length is not finite and > 0; `NotFinite` when the volume overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::volume::prismoidal_volume;
/// // A prism of area 4 and length 3: volume 12.
/// let v = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0).unwrap();
/// assert!((v - 12.0).abs() < 1e-12);
/// ```
pub fn prismoidal_volume<T: Float>(a1: T, am: T, a2: T, length: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("am", am)?;
    check_nonnegative("a2", a2)?;
    check_positive("length", length)?;
    finite((a1 + T::from_u32(4) * am + a2) * (length / T::from_u32(6)))
}

/// The average-end-area volume `length * (a1 + a2) / 2`.
///
/// `a1` and `a2` are the areas of the two ends. The value is exact when the cross-section
/// area changes linearly along `length` (the earthwork rule). The areas are finite and >= 0.
/// `length` is finite and > 0. Operation order: `(a1 + a2) * (1/2) * length`.
///
/// # Errors
///
/// `InvalidInput` `"a1"` or `"a2"` when that area is not finite and >= 0; `"length"` when the
/// length is not finite and > 0; `NotFinite` when the volume overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::volume::average_end_area_volume;
/// // Ends 10 and 16 over a length of 20: volume 260.
/// let v = average_end_area_volume(10.0_f64, 16.0, 20.0).unwrap();
/// assert!((v - 260.0).abs() < 1e-12);
/// ```
pub fn average_end_area_volume<T: Float>(a1: T, a2: T, length: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("a2", a2)?;
    check_positive("length", length)?;
    finite((a1 + a2) * T::HALF * length)
}

/// The volume `height * (a1 + a2 + sqrt(a1 * a2)) / 3` of a frustum with parallel areas `a1`
/// and `a2`.
///
/// The sections are similar. `a2 = 0` is a pyramid. The areas are finite and >= 0. `height`
/// is finite and > 0. The square roots are taken separately, so a large `a1 * a2` does not
/// overflow before the root. Operation order: `(a1 + a2 + sqrt(a1) * sqrt(a2)) * (height / 3)`.
///
/// # Errors
///
/// `InvalidInput` `"a1"` or `"a2"` when that area is not finite and >= 0; `"height"` when the
/// height is not finite and > 0; `NotFinite` when the volume overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::volume::frustum_volume;
/// // Areas 16 and 4, height 3: volume 28.
/// let v = frustum_volume(16.0_f64, 4.0, 3.0).unwrap();
/// assert!((v - 28.0).abs() < 1e-12);
/// ```
pub fn frustum_volume<T: Float>(a1: T, a2: T, height: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("a2", a2)?;
    check_positive("height", height)?;
    finite((a1 + a2 + a1.sqrt() * a2.sqrt()) * (height / T::from_u32(3)))
}

/// The volume `pi * height * (r1 * r1 + r1 * r2 + r2 * r2) / 3` of a cone frustum.
///
/// `r1` and `r2` are the radii of the two circular ends. `r2 = 0` is a cone. The radii are
/// finite and >= 0. `height` is finite and > 0.
/// Operation order: `(r1 * r1 + r1 * r2 + r2 * r2) * (height / 3) * pi`.
///
/// # Errors
///
/// `InvalidInput` `"r1"` or `"r2"` when that radius is not finite and >= 0; `"height"` when
/// the height is not finite and > 0; `NotFinite` when the volume overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::volume::cone_frustum_volume;
/// // A cone of radius 2 and height 6: volume 8 * pi.
/// let v = cone_frustum_volume(2.0_f64, 0.0, 6.0).unwrap();
/// assert!((v - 8.0 * core::f64::consts::PI).abs() < 1e-12);
/// ```
pub fn cone_frustum_volume<T: Float>(r1: T, r2: T, height: T) -> Result<T, Error> {
    check_nonnegative("r1", r1)?;
    check_nonnegative("r2", r2)?;
    check_positive("height", height)?;
    finite((r1 * r1 + r1 * r2 + r2 * r2) * (height / T::from_u32(3)) * T::PI)
}

/// The volume `pi * height * height * (3 * radius - height) / 3` of a spherical cap.
///
/// `radius` is the radius of the sphere and `height` is the height of the cap. `height = radius`
/// is a hemisphere and `height = 2 * radius` is the whole sphere. `radius` is finite and > 0.
/// `height` is finite and in `[0, 2 radius]`.
/// Operation order: `pi * (height * height) * (radius - height / 3)`.
///
/// # Errors
///
/// `InvalidInput` `"radius"` when the radius is not finite and > 0; `"height"` when the height
/// is not finite (`"must be finite"`) or is outside `[0, 2 radius]` (`"must be in [0, 2 radius]"`);
/// `NotFinite` when the volume overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::volume::spherical_cap_volume;
/// // A hemisphere of radius 1: volume 2 * pi / 3.
/// let v = spherical_cap_volume(1.0_f64, 1.0).unwrap();
/// assert!((v - 2.0 * core::f64::consts::PI / 3.0).abs() < 1e-12);
/// ```
pub fn spherical_cap_volume<T: Float>(radius: T, height: T) -> Result<T, Error> {
    check_positive("radius", radius)?;
    check_finite("height", height)?;
    if height < T::ZERO || height > T::TWO * radius {
        return Err(invalid("height", "must be in [0, 2 radius]"));
    }
    finite(T::PI * (height * height) * (radius - height / T::from_u32(3)))
}
