//! AVX2 lane kernels: 4 lanes of f64 or 8 lanes of f32. Each lane does the operations of the
//! scalar code in the same order, with no fused multiply-add. A group with an invalid input or a
//! non-finite value is not trusted: its bad lanes are computed again with the scalar function.
//! Each kernel holds the whole loop, so every intrinsic is inlined into code with AVX2 enabled.
use crate::{Error, Float};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _CMP_LT_OQ, _mm256_add_pd, _mm256_add_ps,
    _mm256_and_pd, _mm256_and_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

/// Reads a lane array as the float type of the same size.
/// # Safety
/// `T` and `U` are `f32` or `f64` with the same size (`Float` is sealed).
const unsafe fn view<T, U, const A: usize>(a: &[T; A]) -> &[U; A] {
    // SAFETY: same size and alignment, by the contract above.
    unsafe { &*core::ptr::from_ref(a).cast::<[U; A]>() }
}

const PRISMOIDAL: u8 = 0;
const AVERAGE_END_AREA: u8 = 1;
const FRUSTUM: u8 = 2;
const CONE_FRUSTUM: u8 = 3;
const SPHERICAL_CAP: u8 = 4;

/// Reads a slice as a slice of the float type of the same size.
/// # Safety
/// As for `view`.
unsafe fn view_slice<T, U>(s: &[T]) -> &[U] {
    // SAFETY: same size and alignment, so the same length covers the same bytes.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

/// The same as `view_slice`, for a mutable slice.
/// # Safety
/// As for `view`.
unsafe fn view_slice_mut<T, U>(s: &mut [T]) -> &mut [U] {
    // SAFETY: same size and alignment, so the same length covers the same bytes.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

// One kernel for a float type. `OP` selects the arithmetic at compile time. Every input slice
// and the output have the same length (the caller checked it).
macro_rules! kernel {
    ($name:ident, $t:ty, $w:literal, $v:ty, $load:ident, $store:ident, $set1:ident, $add:ident,
     $sub:ident, $mul:ident, $div:ident, $sqrt:ident, $cmp:ident, $and:ident, $mask:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<const OP: u8, const N: usize>(
            inputs: &[&[$t]; N],
            out: &mut [Result<$t, Error>],
            fix: &dyn Fn([$t; N]) -> Result<$t, Error>,
        ) {
            let c0 = $set1(0.0);
            let one = $set1(1.0);
            let two = $set1(2.0);
            let four = $set1(4.0);
            let six = $set1(6.0);
            let three = $set1(3.0);
            let half = $set1(0.5);
            let pi = $set1(<$t>::PI);
            let inf = $set1(<$t>::INFINITY);
            let ninf = $sub(c0, inf);
            let ge0 = |v: $v| $cmp::<_CMP_GE_OQ>(v, c0);
            let gt0 = |v: $v| $cmp::<_CMP_GT_OQ>(v, c0);
            let fin = |v: $v| $and($cmp::<_CMP_LT_OQ>(v, inf), $cmp::<_CMP_GT_OQ>(v, ninf));
            let nonneg = |v: $v| $and(ge0(v), fin(v));
            let pos = |v: $v| $and(gt0(v), fin(v));
            let redo = |at: usize| -> Result<$t, Error> {
                fix(core::array::from_fn(|k| {
                    inputs
                        .get(k)
                        .and_then(|s| s.get(at))
                        .copied()
                        .unwrap_or(0.0)
                }))
            };
            let n = out.len();
            let full = n - n % $w;
            let mut at = 0;
            while at < full {
                let ld = |k: usize| -> $v {
                    match inputs.get(k) {
                        // SAFETY: the slice has `n` elements and `at + $w <= n`, so the
                        // unaligned load of `$w` lanes stays in bounds.
                        Some(s) => unsafe { $load(s.as_ptr().add(at)) },
                        None => one,
                    }
                };
                let (p, q, r, s) = (ld(0), ld(1), ld(2), ld(3));
                let (val, ok) = match OP {
                    PRISMOIDAL => (
                        $mul($add($add(p, $mul(four, q)), r), $div(s, six)),
                        $and($and(nonneg(p), nonneg(q)), $and(nonneg(r), pos(s))),
                    ),
                    AVERAGE_END_AREA => (
                        $mul($mul($add(p, q), half), r),
                        $and($and(nonneg(p), nonneg(q)), pos(r)),
                    ),
                    FRUSTUM => (
                        $mul($add($add(p, q), $mul($sqrt(p), $sqrt(q))), $div(r, three)),
                        $and($and(nonneg(p), nonneg(q)), pos(r)),
                    ),
                    CONE_FRUSTUM => (
                        $mul(
                            $mul(
                                $add($add($mul(p, p), $mul(p, q)), $mul(q, q)),
                                $div(r, three),
                            ),
                            pi,
                        ),
                        $and($and(nonneg(p), nonneg(q)), pos(r)),
                    ),
                    _ => (
                        $mul($mul(pi, $mul(q, q)), $sub(p, $div(q, three))),
                        $and(
                            $and(pos(p), fin(q)),
                            $and(ge0(q), $cmp::<_CMP_LE_OQ>(q, $mul(two, p))),
                        ),
                    ),
                };
                let ok = $and(ok, fin(val));
                let mut values = [0.0; $w];
                // SAFETY: `values` holds `$w` lanes, so the unaligned store stays in bounds.
                unsafe { $store(values.as_mut_ptr(), val) };
                let bits = u32::try_from($mask(ok)).unwrap_or(0);
                if let Some(group) = out.get_mut(at..at + $w) {
                    for (j, (slot, value)) in group.iter_mut().zip(values).enumerate() {
                        *slot = if (bits >> j) & 1 == 1 {
                            Ok(value)
                        } else {
                            redo(at + j)
                        };
                    }
                }
                at += $w;
            }
            for (j, slot) in out.iter_mut().enumerate().skip(full) {
                *slot = redo(j);
            }
        }
    };
}

kernel!(
    eval_f64,
    f64,
    4,
    __m256d,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_sqrt_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_movemask_pd
);
kernel!(
    eval_f32,
    f32,
    8,
    __m256,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_sqrt_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_movemask_ps
);

pub(super) fn run<T: Float, const N: usize>(
    op: &str,
    inputs: &[&[T]; N],
    output: &mut [Result<T, Error>],
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> bool {
    let code = match op {
        "prismoidal_volume" => PRISMOIDAL,
        "average_end_area_volume" => AVERAGE_END_AREA,
        "frustum_volume" => FRUSTUM,
        "cone_frustum_volume" => CONE_FRUSTUM,
        "spherical_cap_volume" => SPHERICAL_CAP,
        _ => return false,
    };
    if size_of::<T>() == 8 {
        // SAFETY: `T` has the size of `f64`, so it is `f64` (`Float` is sealed).
        let inputs = inputs.map(|s| unsafe { view_slice::<T, f64>(s) });
        // SAFETY: `T` is `f64`, as above.
        let output = unsafe { view_slice_mut::<Result<T, Error>, Result<f64, Error>>(output) };
        let fix = |a: [f64; N]| {
            // SAFETY: `T` is `f64`, as above.
            let a = unsafe { view::<f64, T, N>(&a) };
            scalar(*a).map(|v| {
                // SAFETY: `T` is `f64`, as above.
                let arr = [v];
                let one = unsafe { view::<T, f64, 1>(&arr) };
                one[0]
            })
        };
        match code {
            PRISMOIDAL => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f64::<PRISMOIDAL, N>(&inputs, output, &fix) }
            }
            AVERAGE_END_AREA => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f64::<AVERAGE_END_AREA, N>(&inputs, output, &fix) }
            }
            FRUSTUM => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f64::<FRUSTUM, N>(&inputs, output, &fix) }
            }
            CONE_FRUSTUM => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f64::<CONE_FRUSTUM, N>(&inputs, output, &fix) }
            }
            _ => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f64::<SPHERICAL_CAP, N>(&inputs, output, &fix) }
            }
        }
    } else {
        // SAFETY: `T` has the size of `f32`, so it is `f32` (`Float` is sealed).
        let inputs = inputs.map(|s| unsafe { view_slice::<T, f32>(s) });
        // SAFETY: `T` is `f32`, as above.
        let output = unsafe { view_slice_mut::<Result<T, Error>, Result<f32, Error>>(output) };
        let fix = |a: [f32; N]| {
            // SAFETY: `T` is `f32`, as above.
            let a = unsafe { view::<f32, T, N>(&a) };
            scalar(*a).map(|v| {
                // SAFETY: `T` is `f32`, as above.
                let arr = [v];
                let one = unsafe { view::<T, f32, 1>(&arr) };
                one[0]
            })
        };
        match code {
            PRISMOIDAL => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f32::<PRISMOIDAL, N>(&inputs, output, &fix) }
            }
            AVERAGE_END_AREA => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f32::<AVERAGE_END_AREA, N>(&inputs, output, &fix) }
            }
            FRUSTUM => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f32::<FRUSTUM, N>(&inputs, output, &fix) }
            }
            CONE_FRUSTUM => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f32::<CONE_FRUSTUM, N>(&inputs, output, &fix) }
            }
            _ => {
                // SAFETY: AVX2 was found by the caller; the slices have the output length.
                unsafe { eval_f32::<SPHERICAL_CAP, N>(&inputs, output, &fix) }
            }
        }
    }
    true
}
