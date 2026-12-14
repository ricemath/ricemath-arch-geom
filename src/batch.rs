//! Batch volume takeoffs. Inputs are parallel slices; output holds one scalar result per lane.
//! All slice lengths must equal the output length. Length faults write nothing.
//! Each lane calls the scalar function, with its exact operation order and errors.
//! Empty slices are valid. Stack chunks hold at most 64 results. Types: f32 and f64.
//! Inputs use scalar units and ranges; volume results are in cubic length units.
use crate::{Error, Float};
use core::fmt;
mod kernel;

/// A slice length differs from the output length; counts are unitless.
/// Same for f32/f64. Citation: none. See the batch function examples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The first input slice with a wrong length, in scalar argument order.
    /// Unitless name; range: scalar arguments. Example: `"a1"`. Citation: none. Same for f32/f64.
    pub name: &'static str,
    /// Required output length, in lanes (usize). Example: 2.
    pub expected: usize,
    /// Actual input length, in lanes (usize). Example: 1.
    pub actual: usize,
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "length of {} is {}, expected {}",
            self.name, self.actual, self.expected
        )
    }
}
impl core::error::Error for BatchError {}

/// Active kernel: `"scalar"`, a unitless name, identical for f32/f64. Citation: none.
/// # Usage
/// Use this to identify the lane kernel.
/// # Examples
/// ```
/// assert_eq!(ricemath_arch_geom::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`frustum_volume_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Returns [`BatchError`] before any write if an input length differs from the output length.
/// Scalar errors affect only their output lane.
/// # Examples
/// ```
/// let mut out = [Err(ricemath_arch_geom::Error::NotFinite)];
/// assert!(ricemath_arch_geom::prismoidal_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &[1.0_f64], &mut out).is_ok());
/// ```
/// # See also
/// [`crate::prismoidal_volume`]. Citation: none cited.
pub fn prismoidal_volume_batch<T: Float>(
    a1: &[T],
    am: &[T],
    a2: &[T],
    length: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [("a1", a1), ("am", am), ("a2", a2), ("length", length)],
        output,
        |[a1, am, a2, length]| crate::prismoidal_volume(a1, am, a2, length),
    )
}

/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Returns [`BatchError`] before any write if an input length differs from the output length.
/// Scalar errors affect only their output lane.
/// # Examples
/// ```
/// let mut out = [Err(ricemath_arch_geom::Error::NotFinite)];
/// assert!(ricemath_arch_geom::average_end_area_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut out).is_ok());
/// ```
/// # See also
/// [`crate::average_end_area_volume`]. Citation: none cited.
pub fn average_end_area_volume_batch<T: Float>(
    a1: &[T],
    a2: &[T],
    length: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [("a1", a1), ("a2", a2), ("length", length)],
        output,
        |[a1, a2, length]| crate::average_end_area_volume(a1, a2, length),
    )
}

/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Returns [`BatchError`] before any write if an input length differs from the output length.
/// Scalar errors affect only their output lane.
/// # Examples
/// ```
/// let mut out = [Err(ricemath_arch_geom::Error::NotFinite)];
/// assert!(ricemath_arch_geom::frustum_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut out).is_ok());
/// ```
/// # See also
/// [`crate::frustum_volume`]. Citation: none cited.
pub fn frustum_volume_batch<T: Float>(
    a1: &[T],
    a2: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [("a1", a1), ("a2", a2), ("height", height)],
        output,
        |[a1, a2, height]| crate::frustum_volume(a1, a2, height),
    )
}

/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Returns [`BatchError`] before any write if an input length differs from the output length.
/// Scalar errors affect only their output lane.
/// # Examples
/// ```
/// let mut out = [Err(ricemath_arch_geom::Error::NotFinite)];
/// assert!(ricemath_arch_geom::cone_frustum_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut out).is_ok());
/// ```
/// # See also
/// [`crate::cone_frustum_volume`]. Citation: none cited.
pub fn cone_frustum_volume_batch<T: Float>(
    r1: &[T],
    r2: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [("r1", r1), ("r2", r2), ("height", height)],
        output,
        |[r1, r2, height]| crate::cone_frustum_volume(r1, r2, height),
    )
}

/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Returns [`BatchError`] before any write if an input length differs from the output length.
/// Scalar errors affect only their output lane.
/// # Examples
/// ```
/// let mut out = [Err(ricemath_arch_geom::Error::NotFinite)];
/// assert!(ricemath_arch_geom::spherical_cap_volume_batch(&[1.0_f64], &[1.0_f64], &mut out).is_ok());
/// ```
/// # See also
/// [`crate::spherical_cap_volume`]. Citation: none cited.
pub fn spherical_cap_volume_batch<T: Float>(
    radius: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [("radius", radius), ("height", height)],
        output,
        |[radius, height]| crate::spherical_cap_volume(radius, height),
    )
}
