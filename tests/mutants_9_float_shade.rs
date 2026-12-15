//! Boundary checks near the equivalent mutants of `docs/mutants/9-float-shade.md`.
use ricemath_arch_geom::Float;
use ricemath_arch_geom::polygon::polygon_with_holes_props;
use ricemath_arch_geom::shade::shadow_angles;

#[test]
fn f32_conversion_keeps_nan_payload_and_sign() {
    let v = f64::from_bits(0xfff8_0000_2000_0000);
    let r = <f32 as Float>::from_f64(v);
    assert_eq!(r.to_bits(), 0xffc0_0001);
}

#[test]
fn f32_conversion_of_subnormal_and_edge_values() {
    assert_eq!(
        <f32 as Float>::from_f64(f64::from_bits(0x36a0_0000_0000_0000)).to_bits(),
        0x0000_0001
    );
    assert_eq!(<f32 as Float>::from_f64(-1.0).to_bits(), 0xbf80_0000);
    assert_eq!(
        <f32 as Float>::from_f64(f64::INFINITY).to_bits(),
        0x7f80_0000
    );
}

#[test]
fn counts_are_exact_at_limits() {
    assert_eq!(Float::to_count(0.0_f64), Some(0));
    assert_eq!(Float::to_count(1.0_f64), Some(1));
    assert_eq!(Float::to_count(16_777_216.0_f64), Some(16_777_216));
    assert_eq!(Float::to_count(16_777_217.0_f64), None);
}

#[test]
fn shadow_angle_at_pi_keeps_sign() {
    let a = shadow_angles(0.5_f64, core::f64::consts::PI, 0.0).unwrap();
    assert_eq!(a.horizontal.to_bits(), core::f64::consts::PI.to_bits());
    let b = shadow_angles(0.5_f64, -core::f64::consts::PI, 0.0).unwrap();
    assert_eq!(b.horizontal.to_bits(), core::f64::consts::PI.to_bits());
}

#[test]
fn hole_equal_to_outer_is_rejected() {
    let sq = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    assert!(polygon_with_holes_props(&sq, &[&sq[..]]).is_err());
}
