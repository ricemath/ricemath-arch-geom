//! AVX2 lane kernels: 4 lanes of f64 or 8 lanes of f32. Each lane does the operations of the
//! scalar code in the same order, with no fused multiply-add.
use crate::{Error, Float};
use core::arch::x86_64::*;

/// Reads a lane array as another float type of the same size.
/// # Safety
/// `T` and `U` are `f32` or `f64` with the same size (`Float` is sealed).
const unsafe fn view<T, U, const A: usize>(a: &[T; A]) -> &[U; A] {
    // SAFETY: same size and alignment, by the contract above.
    unsafe { &*core::ptr::from_ref(a).cast::<[U; A]>() }
}

/// The same as `view`, for a mutable array.
/// # Safety
/// As for `view`.
const unsafe fn view_mut<T, U, const A: usize>(a: &mut [T; A]) -> &mut [U; A] {
    // SAFETY: same size and alignment, by the contract above.
    unsafe { &mut *core::ptr::from_mut(a).cast::<[U; A]>() }
}

// One vector evaluation: loads the inputs and constants, gives the value lanes and a bit mask of
// the lanes with valid inputs and a finite value.
macro_rules! kernel {
    ($name:ident, $t:ty, $w:literal, $v:ty, $load:ident, $store:ident, $add:ident, $mul:ident,
     $div:ident, $sqrt:ident, $cmp:ident, $and:ident, $andnot:ident, $mask:ident) => {
        #[target_feature(enable = "avx2")]
        fn $name<const N: usize>(op: &str, a: &[[$t; $w]; N], k: &[[$t; $w]; 8], out: &mut [$t; $w]) -> u32 {
            // SAFETY: each array holds `$w` lanes, so the unaligned loads stay in bounds.
            let ld = |p: &[$t; $w]| -> $v { unsafe { $load(p.as_ptr()) } };
            let x: [$v; N] = core::array::from_fn(|i| a.get(i).map_or(ld(&k[0]), ld));
            let [c0, c1, c2, c3, c4, c5, inf, sign] = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| ld(&k[i]));
            let ge0 = |v: $v| $cmp::<_CMP_GE_OQ>(v, c0);
            let gt0 = |v: $v| $cmp::<_CMP_GT_OQ>(v, c0);
            let fin = |v: $v| $cmp::<_CMP_LT_OQ>($andnot(sign, v), inf);
            let nonneg = |v: $v| $and(ge0(v), fin(v));
            let pos = |v: $v| $and(gt0(v), fin(v));
            let [p, q, r, s] = [0, 1, 2, 3].map(|i| x.get(i).copied().unwrap_or(c0));
            // k: 0 zero, 1 four or two, 2 six or half, 3 three, 4 half or pi, 5 pi.
            let (val, ok) = match op {
                "prismoidal_volume" => (
                    $mul($add($add(p, $mul(c1, q)), r), $div(s, c2)),
                    $and($and(nonneg(p), nonneg(q)), $and(nonneg(r), pos(s))),
                ),
                "average_end_area_volume" => (
                    $mul($mul($add(p, q), c4), r),
                    $and($and(nonneg(p), nonneg(q)), pos(r)),
                ),
                "frustum_volume" => (
                    $mul($add($add(p, q), $mul($sqrt(p), $sqrt(q))), $div(r, c3)),
                    $and($and(nonneg(p), nonneg(q)), pos(r)),
                ),
                "cone_frustum_volume" => (
                    $mul($mul($add($add($mul(p, p), $mul(p, q)), $mul(q, q)), $div(r, c3)), c5),
                    $and($and(nonneg(p), nonneg(q)), pos(r)),
                ),
                _ => (
                    $mul($mul(c5, $mul(q, q)), $add_sub(p, $div(q, c3))),
                    $and($and(pos(p), fin(q)), $and(ge0(q), $cmp::<_CMP_LE_OQ>(q, $mul(c1, p)))),
                ),
            };
            let ok = $and(ok, fin(val));
            // SAFETY: `out` holds `$w` lanes, so the unaligned store stays in bounds.
            unsafe { $store(out.as_mut_ptr(), val) };
            let _ = c2;
            $mask($crate::simd::x86_64::bits(ok)) as u32
        }
    };
}
