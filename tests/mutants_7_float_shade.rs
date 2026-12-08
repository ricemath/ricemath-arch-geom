//! Evidence for the equivalent mutations of the two `d > PI` wraps in `shadow_angles`,
//! listed in `docs/mutants/7-float-shade.md`. A difference of exactly a half turn must
//! come out as `+PI`, whether a wrap leaves it or takes it to `-PI` and back. No test can
//! kill an equivalent mutant.

use ricemath_arch_geom::{Float, shadow_angles};

/// `(azimuth, wall_azimuth)` pairs whose exact difference is plus or minus a half turn.
fn half_turns_give_plus_pi<T: Float + core::fmt::Debug>() {
    let half = T::HALF * T::PI;
    for (azimuth, wall) in [
        (T::PI, T::ZERO),
        (-T::PI, T::ZERO),
        (T::ZERO, T::PI),
        (T::ZERO, -T::PI),
        (half, -half),
        (-half, half),
        (T::TAU, T::PI),
    ] {
        let s = shadow_angles(T::HALF, azimuth, wall).unwrap();
        assert_eq!(s.horizontal, T::PI, "{azimuth:?} - {wall:?}");
        assert!(!s.facing, "{azimuth:?} - {wall:?}");
    }
}

#[test]
fn a_half_turn_gives_plus_pi_in_both_types() {
    half_turns_give_plus_pi::<f32>();
    half_turns_give_plus_pi::<f64>();
}

#[test]
fn three_half_turns_reach_the_second_wrap_in_f64() {
    // `3 * PI` is exact in binary64, so the first wrap leaves exactly `PI`.
    let s = shadow_angles(0.5_f64, core::f64::consts::TAU, -core::f64::consts::PI).unwrap();
    assert_eq!(s.horizontal.to_bits(), core::f64::consts::PI.to_bits());
}
