//! SIMD lane kernels. The scalar function is the definition: a lane that is not a plain valid
//! case with a finite result is computed again by the scalar function.
use crate::{Error, Float};
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar lane kernel when `on` is true. Test hook; results do not change.
/// # Usage
/// Call with `true` to compare the kernels, and with `false` to restore the choice by processor.
/// # Examples
/// ```ignore
/// ricemath_arch_geom::batch::force_scalar(true);
/// assert_eq!(ricemath_arch_geom::batch_kernel(), "scalar");
/// ```
/// # How it fits
///
/// Call [`batch_kernel`](crate::batch_kernel) after it to read which kernel runs.
///
/// # See also
/// [`crate::batch_kernel`].
#[doc(hidden)]
pub fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// Name of the kernel in use.
pub(crate) fn kernel() -> &'static str {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if !FORCE_SCALAR.load(Ordering::Relaxed) && std::is_x86_feature_detected!("avx2") {
        return "avx2";
    }
    #[cfg(target_arch = "aarch64")]
    if !FORCE_SCALAR.load(Ordering::Relaxed) {
        return "neon";
    }
    "scalar"
}

/// Runs the named operation with the vector kernel. Returns false when the scalar kernel must run.
pub(crate) fn run<T: Float, const N: usize>(
    op: &str,
    inputs: &[&[T]; N],
    output: &mut [Result<T, Error>],
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    if kernel() == "avx2" {
        return x86_64::run(op, inputs, output, scalar);
    }
    #[cfg(target_arch = "aarch64")]
    if kernel() == "neon" {
        return aarch64::run(op, inputs, output, scalar);
    }
    let _ = (op, inputs, output, scalar);
    false
}
