//! Scan evidence for the equivalent `shadow_angles` and `finite_overhang_shade` mutations
//! listed in `docs/mutants/5-float-shade.md`. These tests support the equivalence claims;
//! no test can kill an equivalent mutant.

use ricemath_arch_geom::Float;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::shadow_angles;

/// The next value toward positive infinity (finite, nonzero `x` only).
fn up_f32(x: f32) -> f32 {
    let b = x.to_bits();
    f32::from_bits(if x > 0.0 { b + 1 } else { b - 1 })
}

fn up_f64(x: f64) -> f64 {
    let b = x.to_bits();
    f64::from_bits(if x > 0.0 { b + 1 } else { b - 1 })
}

/// Given azimuths near a quarter turn from the wall, the cosine is never zero, so
/// `cd > 0` and `cd >= 0` select the same `facing` value.
fn quarter_turn_scan<T: Float>(start: T, step: fn(T) -> T, count: u32) {
    let mut d = start;
    for _ in 0..count {
        let c = d.cos();
        assert!(c.to_f64() != 0.0, "cosine is zero at {}", d.to_f64());
        let s = shadow_angles(T::HALF, d, T::ZERO).unwrap();
        assert_eq!(s.facing, c > T::ZERO);
        d = step(d);
    }
}

#[test]
fn cosine_near_a_quarter_turn_is_never_zero() {
    // Start 2048 steps below each quarter turn and walk 4096 steps up.
    for q in [core::f32::consts::FRAC_PI_2, -core::f32::consts::FRAC_PI_2] {
        let start = f32::from_bits(q.to_bits() - 2048);
        let start = if q > 0.0 {
            start
        } else {
            f32::from_bits(q.to_bits() + 2048)
        };
        quarter_turn_scan::<f32>(start, up_f32, 4096);
    }
    for q in [core::f64::consts::FRAC_PI_2, -core::f64::consts::FRAC_PI_2] {
        let start = f64::from_bits(q.to_bits() - 2048);
        let start = if q > 0.0 {
            start
        } else {
            f64::from_bits(q.to_bits() + 2048)
        };
        quarter_turn_scan::<f64>(start, up_f64, 4096);
    }
}

fn signed_zero_ignores_extensions<T: Float>() {
    // Given a zero horizontal angle of either sign and unequal side extensions, the
    // fraction is the plateau value, the same bits as with no extension.
    let plain = FiniteOverhang {
        projection: T::ONE,
        gap: T::ZERO,
        left: T::ZERO,
        right: T::ZERO,
    };
    let sided = FiniteOverhang {
        projection: T::ONE,
        gap: T::ZERO,
        left: T::ZERO,
        right: T::TWO,
    };
    let base = finite_overhang_shade(&plain, T::ONE, T::TWO, T::HALF, T::ZERO).unwrap();
    for h in [T::ZERO, -T::ZERO] {
        let f = finite_overhang_shade(&sided, T::ONE, T::TWO, T::HALF, h).unwrap();
        assert_eq!(f.to_f64().to_bits(), base.to_f64().to_bits());
    }
    // A plateau value strictly between zero and one shows the early branch ran.
    assert!(base > T::ZERO && base < T::ONE);
}

#[test]
fn signed_zero_horizontal_angle_takes_the_early_branch() {
    signed_zero_ignores_extensions::<f32>();
    signed_zero_ignores_extensions::<f64>();
}
