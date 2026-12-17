//! NEON lane kernels: 2 lanes of f64 or 4 lanes of f32. Each lane does the operations of the
//! scalar code in the same order, with no fused multiply-add. A lane with an invalid input or a
//! non-finite value is not trusted: it is computed again with the scalar function.
use crate::{Error, Float};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vandq_u32, vandq_u64, vcgeq_f32, vcgeq_f64,
    vcgtq_f32, vcgtq_f64, vcleq_f32, vcleq_f64, vcltq_f32, vcltq_f64, vdivq_f32, vdivq_f64,
    vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vsqrtq_f32, vsqrtq_f64, vst1q_f32, vst1q_f64,
    vst1q_u32, vst1q_u64, vsubq_f32, vsubq_f64,
};

/// Reads a lane array as the float type of the same size.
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

// Constants k: 0 zero, 1 two, 2 four, 3 six, 4 three, 5 half, 6 pi, 7 infinity.
macro_rules! kernel {
    ($name:ident, $t:ty, $w:literal, $v:ty, $load:ident, $store:ident, $add:ident, $sub:ident,
     $mul:ident, $div:ident, $sqrt:ident, $ge:ident, $gt:ident, $lt:ident, $le:ident,
     $and:ident, $mask:ident) => {
        #[target_feature(enable = "neon")]
        fn $name<const N: usize>(
            op: &str,
            a: &[[$t; $w]; N],
            k: &[[$t; $w]; 8],
            out: &mut [$t; $w],
        ) -> u32 {
            let ld = |p: &[$t; $w]| -> $v {
                // SAFETY: the array holds `$w` lanes, so the unaligned load stays in bounds.
                unsafe { $load(p.as_ptr()) }
            };
            let [c0, two, four, six, three, half, pi, inf] = k.each_ref().map(ld);
            let ninf = $sub(c0, inf);
            let ge0 = |v: $v| $ge(v, c0);
            let gt0 = |v: $v| $gt(v, c0);
            let fin = |v: $v| $and($lt(v, inf), $gt(v, ninf));
            let nonneg = |v: $v| $and(ge0(v), fin(v));
            let pos = |v: $v| $and(gt0(v), fin(v));
            let mut x = [c0; 4];
            for (slot, lane) in x.iter_mut().zip(a) {
                *slot = ld(lane);
            }
            let [p, q, r, s] = x;
            let (val, ok) = match op {
                "prismoidal_volume" => (
                    $mul($add($add(p, $mul(four, q)), r), $div(s, six)),
                    $and($and(nonneg(p), nonneg(q)), $and(nonneg(r), pos(s))),
                ),
                "average_end_area_volume" => (
                    $mul($mul($add(p, q), half), r),
                    $and($and(nonneg(p), nonneg(q)), pos(r)),
                ),
                "frustum_volume" => (
                    $mul($add($add(p, q), $mul($sqrt(p), $sqrt(q))), $div(r, three)),
                    $and($and(nonneg(p), nonneg(q)), pos(r)),
                ),
                "cone_frustum_volume" => (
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
                    $and($and(pos(p), fin(q)), $and(ge0(q), $le(q, $mul(two, p)))),
                ),
            };
            let ok = $and(ok, fin(val));
            // SAFETY: `out` holds `$w` lanes, so the unaligned store stays in bounds.
            unsafe { $store(out.as_mut_ptr(), val) };
            let mut masks = [0; $w];
            // SAFETY: `masks` holds `$w` lanes of the comparison mask type.
            unsafe { $mask(masks.as_mut_ptr(), ok) };
            masks
                .into_iter()
                .enumerate()
                .fold(0, |bits, (i, m)| bits | (u32::from(m != 0) << i))
        }
    };
}

kernel!(
    eval_f64,
    f64,
    2,
    float64x2_t,
    vld1q_f64,
    vst1q_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vsqrtq_f64,
    vcgeq_f64,
    vcgtq_f64,
    vcltq_f64,
    vcleq_f64,
    vandq_u64,
    vst1q_u64
);
kernel!(
    eval_f32,
    f32,
    4,
    float32x4_t,
    vld1q_f32,
    vst1q_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vsqrtq_f32,
    vcgeq_f32,
    vcgtq_f32,
    vcltq_f32,
    vcleq_f32,
    vandq_u32,
    vst1q_u32
);

fn drive<T: Float, const W: usize, const N: usize>(
    inputs: &[&[T]; N],
    output: &mut [Result<T, Error>],
    scalar: &impl Fn([T; N]) -> Result<T, Error>,
    eval: impl Fn(&[[T; W]; N], &[[T; W]; 8], &mut [T; W]) -> u32,
) {
    let k = [
        T::ZERO,
        T::TWO,
        T::from_u32(4),
        T::from_u32(6),
        T::from_u32(3),
        T::HALF,
        T::PI,
        T::INFINITY,
    ]
    .map(|c| [c; W]);
    for (at, chunk) in output.chunks_mut(W).enumerate() {
        let args: [[T; W]; N] = core::array::from_fn(|i| {
            let from = inputs.get(i).and_then(|v| v.get(at * W..)).unwrap_or(&[]);
            core::array::from_fn(|j| from.get(j).copied().unwrap_or(T::ONE))
        });
        let mut values = [T::ZERO; W];
        let ok = if chunk.len() == W {
            eval(&args, &k, &mut values)
        } else {
            0
        };
        for (j, (slot, value)) in chunk.iter_mut().zip(values).enumerate() {
            *slot = if (ok >> j) & 1 == 1 {
                Ok(value)
            } else {
                scalar(core::array::from_fn(|i| {
                    args.get(i)
                        .and_then(|l| l.get(j))
                        .copied()
                        .unwrap_or(T::ZERO)
                }))
            };
        }
    }
}

pub(super) fn run<T: Float, const N: usize>(
    op: &str,
    inputs: &[&[T]; N],
    output: &mut [Result<T, Error>],
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> bool {
    if size_of::<T>() == 8 {
        drive::<T, 2, N>(inputs, output, &scalar, |a, k, o| {
            // SAFETY: `T` has the size of `f64`, so it is `f64`.
            let a = unsafe { view(a) };
            // SAFETY: `T` is `f64`, as above.
            let k = unsafe { view(k) };
            // SAFETY: `T` is `f64`, as above.
            let o = unsafe { view_mut(o) };
            // SAFETY: NEON is part of the ARM64 target baseline.
            unsafe { eval_f64(op, a, k, o) }
        });
    } else {
        drive::<T, 4, N>(inputs, output, &scalar, |a, k, o| {
            // SAFETY: `T` has the size of `f32`, so it is `f32`.
            let a = unsafe { view(a) };
            // SAFETY: `T` is `f32`, as above.
            let k = unsafe { view(k) };
            // SAFETY: `T` is `f32`, as above.
            let o = unsafe { view_mut(o) };
            // SAFETY: NEON is part of the ARM64 target baseline.
            unsafe { eval_f32(op, a, k, o) }
        });
    }
    true
}
