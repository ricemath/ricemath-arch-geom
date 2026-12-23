//! Parallel volume slices use scalar units, ranges and types (f32/f64), with cubic volume results.
//! All lengths must equal the output length; empty slices are valid. Length faults write nothing.
//! Each lane calls the scalar function unchanged, in chunks of at most 64 with scalar stack storage.
use crate::{Error, Float};
use core::fmt;
mod kernel;
#[cfg(feature = "simd")]
#[doc(hidden)]
pub use crate::simd::force_scalar;

/// A slice length differs from the output length; unitless counts. Range: slice lengths.
/// Same for f32/f64. Citation: none. See the batch function examples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// Unitless name; range: scalar arguments. Example: `"a1"`. Citation: none. Same for f32/f64.
    pub name: &'static str,
    /// Required output length. Units: lanes; range: usize. Example: 2. Citation: none. Same for f32/f64.
    pub expected: usize,
    /// Actual input length. Units: lanes; range: usize. Example: 1. Citation: none. Same for f32/f64.
    pub actual: usize,
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.name)?;
        write!(f, "{} != {}", self.actual, self.expected)
    }
}
impl core::error::Error for BatchError {}

/// Active kernel, unitless. Range: `"scalar"`, `"avx2"` or `"neon"`, identical for f32/f64. Citation: none.
/// # Usage
/// Use this to identify the lane kernel.
/// # Examples
///     assert!(!ricemath_arch_geom::batch_kernel().is_empty());
/// # How it fits
///
/// It reports on the kernel of [`frustum_volume_batch`] and the other batch functions. It takes no input and does no geometry.
/// For the idea behind it, see [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`frustum_volume_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    return crate::simd::kernel();
    #[cfg(not(feature = "simd"))]
    "scalar"
}

/// Computes many prismoidal volume results in one call. Use it when you have a long list of inputs.
///
/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Length faults return [`BatchError`] without writes; scalar errors affect only their lane.
/// # Examples
///     assert!(ricemath_arch_geom::prismoidal_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &[1.0_f64], &mut [Ok(0.0)]).is_ok());
/// # How it fits
///
/// Use [`prismoidal_volume`](crate::volume::prismoidal_volume) for one set of values. [`batch_kernel`] names the kernel that runs.
/// For the idea behind it, see [prismatoid](https://en.wikipedia.org/wiki/Prismatoid).
///
/// # See also
/// [`crate::prismoidal_volume`]. Citation: none cited.
pub fn prismoidal_volume_batch<T: Float>(
    a1: &[T],
    am: &[T],
    a2: &[T],
    length: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::apply!(output, prismoidal_volume, [a1, am, a2, length])
}

/// Computes many average end area volume results in one call. Use it when you have a long list of inputs.
///
/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Length faults return [`BatchError`] without writes; scalar errors affect only their lane.
/// # Examples
///     assert!(ricemath_arch_geom::average_end_area_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut [Ok(0.0)]).is_ok());
/// # How it fits
///
/// Use [`average_end_area_volume`](crate::volume::average_end_area_volume) for one set of values. [`batch_kernel`] names the kernel that runs.
/// For the idea behind it, see [earthworks](https://en.wikipedia.org/wiki/Earthworks_(engineering)).
///
/// # See also
/// [`crate::average_end_area_volume`]. Citation: none cited.
pub fn average_end_area_volume_batch<T: Float>(
    a1: &[T],
    a2: &[T],
    length: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::apply!(output, average_end_area_volume, [a1, a2, length])
}

/// Computes many frustum volume results in one call. Use it when you have a long list of inputs.
///
/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Length faults return [`BatchError`] without writes; scalar errors affect only their lane.
/// # Examples
///     assert!(ricemath_arch_geom::frustum_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut [Ok(0.0)]).is_ok());
/// # How it fits
///
/// Use [`frustum_volume`](crate::volume::frustum_volume) for one set of values. [`batch_kernel`] names the kernel that runs.
/// For the idea behind it, see [frustum](https://en.wikipedia.org/wiki/Frustum).
///
/// # See also
/// [`crate::frustum_volume`]. Citation: none cited.
pub fn frustum_volume_batch<T: Float>(
    a1: &[T],
    a2: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::apply!(output, frustum_volume, [a1, a2, height])
}

/// Computes many cone frustum volume results in one call. Use it when you have a long list of inputs.
///
/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Length faults return [`BatchError`] without writes; scalar errors affect only their lane.
/// # Examples
///     assert!(ricemath_arch_geom::cone_frustum_volume_batch(&[1.0_f64], &[1.0_f64], &[1.0_f64], &mut [Ok(0.0)]).is_ok());
/// # How it fits
///
/// Use [`cone_frustum_volume`](crate::volume::cone_frustum_volume) for one set of values. [`batch_kernel`] names the kernel that runs.
/// For the idea behind it, see [frustum](https://en.wikipedia.org/wiki/Frustum).
///
/// # See also
/// [`crate::cone_frustum_volume`]. Citation: none cited.
pub fn cone_frustum_volume_batch<T: Float>(
    r1: &[T],
    r2: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::apply!(output, cone_frustum_volume, [r1, r2, height])
}

/// Computes many spherical cap volume results in one call. Use it when you have a long list of inputs.
///
/// # Usage
/// Supply equal-length slices, with scalar units and ranges (f32/f64); empty is valid.
/// # Errors
/// Length faults return [`BatchError`] without writes; scalar errors affect only their lane.
/// # Examples
///     assert!(ricemath_arch_geom::spherical_cap_volume_batch(&[1.0_f64], &[1.0_f64], &mut [Ok(0.0)]).is_ok());
/// # How it fits
///
/// Use [`spherical_cap_volume`](crate::volume::spherical_cap_volume) for one set of values. [`batch_kernel`] names the kernel that runs.
/// For the idea behind it, see [spherical cap](https://en.wikipedia.org/wiki/Spherical_cap).
///
/// # See also
/// [`crate::spherical_cap_volume`]. Citation: none cited.
pub fn spherical_cap_volume_batch<T: Float>(
    radius: &[T],
    height: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::apply!(output, spherical_cap_volume, [radius, height])
}
